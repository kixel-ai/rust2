//! TypeScript over the C ABI for Web and Node, including the shared @rust2/std package.

mod javascript;
#[cfg(test)]
mod test;

pub use javascript::emit as javascript;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::hash::Hasher;

use rust2_c::abi::{self, Abi, Back, Lent, Ty, pascal};
use rust2_c::doc;
use rust2_c::glue::std_version;
use rust2_c::header::camel;
use rust2_ir::ir::{Access, Collection, Family, Function, FutureOutput, Int, Mutability, Type};
use rust2_ir::{Package, StableHasher};

const STD: &str = include_str!("../runtime/std.ts");
const STD_PACKAGE: &str = include_str!("../runtime/std.json");

/// The npm package every binding's runtime imports what each export shares from, by its
/// name: `@rust2/std`, of [`STD`].
pub const STD_NAME: &str = "@rust2/std";

/// What the generator writes: each TypeScript file by its name under `web/` or `node/`, and the Rust
/// glue the crate's `web` or `node` feature builds.
pub struct Output {
	pub names: BTreeMap<String, String>,
	pub files: Vec<(String, String)>,
	pub glue: String,
}

/// What each generated file holds where its binding's glue contract goes, as hex digits, until
/// [`seal`] writes it: control characters, which no name or doc a file holds carries.
pub const GLUE: &str = "\u{1}rust2 glue\u{1}";

/// Write the glue contract of a binding into each of its files, `files`, and its Rust `glue`:
/// the C header's `contract` hashed with every one of them and `runtimes`, the sources the
/// native side builds beside them, so a native build and TypeScript of different
/// generations, even of one C header, refuse each other at `load`.
pub fn seal(contract: u64, files: &mut [(String, String)], glue: &mut String, runtimes: &[&str]) {
	let mut hasher = StableHasher::new();
	hasher.write_u64(contract);
	let mut part = |text: &str| {
		hasher.write_usize(text.len());
		hasher.write(text.as_bytes());
	};
	for (name, text) in files.iter() {
		part(name);
		part(text);
	}
	part(glue);
	runtimes.iter().for_each(|runtime| part(runtime));
	let hex = format!("{:016x}", Hasher::finish(&hasher));
	for text in (files.iter_mut().map(|(_, text)| text)).chain([glue]) {
		if text.contains(GLUE) {
			*text = text.replace(GLUE, &hex);
		}
	}
}

/// Names a type may not take: a file beside it, case aside, as a case-insensitive file
/// system sees them, and the globals the generated modules name.
const TAKEN: &[&str] = &[
	"Index",
	"Rt",
	"Glue",
	"Host",
	"Array",
	"ArrayBuffer",
	"BigInt",
	"BigInt64Array",
	"BigUint64Array",
	"Boolean",
	"DataView",
	"Error",
	"Float32Array",
	"Float64Array",
	"Function",
	"InstanceType",
	"Int8Array",
	"Int16Array",
	"Int32Array",
	"Map",
	"Math",
	"Number",
	"Object",
	"Promise",
	"RangeError",
	"Record",
	"Set",
	"String",
	"Symbol",
	"Uint8Array",
	"Uint16Array",
	"Uint32Array",
	"WebAssembly",
	// The type parameter of a function generic over its input future's output.
	"T",
];

/// Words no parameter may be, which take a trailing `_`: TypeScript's reserved words and
/// the modules every generated file imports.
pub const RESERVED: &[&str] = &[
	"break",
	"case",
	"catch",
	"class",
	"const",
	"continue",
	"debugger",
	"default",
	"delete",
	"do",
	"else",
	"enum",
	"export",
	"extends",
	"false",
	"finally",
	"for",
	"function",
	"if",
	"import",
	"in",
	"instanceof",
	"new",
	"null",
	"return",
	"super",
	"switch",
	"this",
	"throw",
	"true",
	"try",
	"typeof",
	"var",
	"void",
	"while",
	"with",
	"let",
	"static",
	"yield",
	"await",
	"implements",
	"interface",
	"package",
	"private",
	"protected",
	"public",
	"arguments",
	"eval",
	"undefined",
	"rt",
	"g",
	"std",
];

/// Each exported type's name, by its C name.
pub fn classes(abi: &Abi<'_>) -> HashMap<String, String> {
	let ranges: BTreeSet<String> = (abi.ranges.keys())
		.map(|c| pascal(&c[abi.prefix.len() + 1..]))
		.collect();
	let taken = |name: &str| TAKEN.contains(&name) || ranges.contains(name);
	abi.classes(|_| (String::new(), 0), taken)
}

/// The targets of `mask`, by their indices among the API's.
pub fn indices(mask: u64) -> Vec<String> {
	(0..64).filter(|i| mask >> i & 1 == 1).map(|i| i.to_string()).collect()
}

/// The npm package the binding is, named and versioned as the facade: each module by its
/// name, the Web runtime as `<package>/rt`, and the module `cargo build` makes, which the
/// package holds beside them, with `@rust2/std` as a peer, which asks for the app's one copy
/// rather than nesting a second whose classes no other export's values match.
pub fn package_json(facade: &Package, lib: &str, node: bool) -> String {
	// By hand, since a condition's order is its precedence: `types` before `default`.
	let json = |s: &str| serde_json::Value::from(s).to_string();
	let module = |path: &str| format!("{{ \"types\": \"./{path}.d.ts\", \"default\": \"./{path}.js\" }}");
	// The `@rust2/std` this rust2 holds, or any later one of its ABI.
	let (std_name, std) = (json(STD_NAME), json(&format!("^{}", std_version("web"))));
	if node {
		return format!(
			"{{\n\t\"name\": {},\n\t\"version\": {},\n\t\"description\": {},\n\t\"type\": \"module\",\n\t\"sideEffects\": [\"./index.js\"],\n\t\"exports\": {{\n\t\t\".\": {},\n\t\t\"./{lib}.node\": \"./{lib}.node\",\n\t\t\"./*\": {}\n\t}},\n\t\"peerDependencies\": {{\n\t\t{std_name}: {std}\n\t}},\n\t\"files\": [\"*.js\", \"*.d.ts\", \"{lib}.node\"]\n}}\n",
			json(&facade.name),
			json(&facade.version),
			json(&format!(
				"The pub API of {} for Node, generated by rust2-ffi",
				facade.name
			)),
			module("index"),
			module("*"),
			std_name = std_name,
			std = std,
		);
	}
	format!(
		"{{\n\t\"name\": {},\n\t\"version\": {},\n\t\"description\": {},\n\t\"type\": \"module\",\n\t\"sideEffects\": false,\n\t\"exports\": {{\n\t\t\".\": {},\n\t\t\"./{lib}.wasm\": \"./{lib}.wasm\",\n\t\t\"./*\": {}\n\t}},\n\t\"peerDependencies\": {{\n\t\t{std_name}: {std}\n\t}},\n\t\"files\": [\"*.js\", \"*.d.ts\", \"{lib}.wasm\"]\n}}\n",
		json(&facade.name),
		json(&facade.version),
		json(&format!(
			"The pub API of {} for the web, generated by rust2-ffi",
			facade.name
		)),
		module("index"),
		module("*"),
		std_name = std_name,
		std = std,
	)
}

/// The import of `@rust2/std`, as `std`.
pub fn std_import() -> String {
	format!("import * as std from \"{STD_NAME}\";\n")
}

/// `@rust2/std` as npm takes it, into `dir`: its `package.json`, its TypeScript, the
/// JavaScript and declarations made of it, and rust2's license files.
pub fn write_std(dir: &std::path::Path) -> Result<(), String> {
	let (js, dts) = javascript::emit("std.ts", STD)?;
	// Keep the template's export conditions in order: TypeScript needs `types` before `default`.
	let manifest = STD_PACKAGE.replace("$RUST2_STD_VERSION", std_version("web"));
	let files = [
		("package.json", manifest.as_str()),
		("std.ts", STD),
		("std.js", &js),
		("std.d.ts", &dts),
		("LICENSE-MIT", include_str!("../../../LICENSE-MIT")),
		("LICENSE-APACHE", include_str!("../../../LICENSE-APACHE")),
	];
	std::fs::create_dir_all(dir).map_err(|err| format!("creating {}: {err}", dir.display()))?;
	for (name, text) in files {
		let path = dir.join(name);
		std::fs::write(&path, text).map_err(|err| format!("writing {}: {err}", path.display()))?;
	}
	Ok(())
}

/// Whether `code` names `name` as a whole identifier, not a property, or for a `name`
/// ending in `.`, reads a member of it.
pub fn uses(code: &str, name: &str) -> bool {
	let ident = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$';
	code.match_indices(name).any(|(at, _)| {
		let before = code[..at].chars().next_back();
		let after = code[at + name.len()..].chars().next();
		let whole = name.ends_with('.') || !after.is_some_and(ident);
		!before.is_some_and(|c| ident(c) || c == '.' || c == '"') && whole
	})
}

/// The type-only imports of `refs`, by the module each type is, but `module`'s own.
pub fn type_imports(refs: &BTreeSet<String>, module: &str) -> String {
	(refs.iter())
		.filter(|name| name.as_str() != module)
		.map(|name| format!("import type {{ {name} }} from \"./{name}.ts\";\n"))
		.collect()
}

/// Code ending in one newline.
pub fn trim(mut code: String) -> String {
	while code.ends_with("\n\n") {
		code.pop();
	}
	if !code.ends_with('\n') {
		code.push('\n');
	}
	code
}

/// A module's code, the types it names of other modules, and what it exports by another
/// name than its local one, as a reserved word must.
#[derive(Default)]
pub struct Module {
	pub refs: BTreeSet<String>,
	pub body: String,
	/// Each export by its local name.
	pub renames: BTreeMap<String, String>,
	/// The names it exports.
	pub exports: BTreeSet<String>,
}

/// Only lifted values guarantee a private copy. Parameters and shared declarations accept either backing.
#[derive(Clone, Copy)]
pub enum Position {
	Shared,
	Output,
}

fn bytes_t(position: Position) -> String {
	match position {
		Position::Shared => "Uint8Array".to_string(),
		Position::Output => "Uint8Array<ArrayBuffer>".to_string(),
	}
}

/// TypeScript names, declarations and links shared by the two JavaScript hosts.
pub struct Surface<'a> {
	pub abi: &'a Abi<'a>,
	pub mask: u64,
	pub node: bool,
	pub classes: HashMap<String, String>,
	pub module: String,
	pub modules: BTreeMap<String, Module>,
	pub locked: BTreeMap<String, String>,
	pub uses_str_ref: bool,
	pub uses_bytes_ref: bool,
	pub payload: &'static str,
}
impl<'a> Surface<'a> {
	/// Start a namespace for one binding and its targets.
	pub fn new(abi: &'a Abi<'a>, mask: u64, node: bool) -> Self {
		let classes = classes(abi);
		Self {
			abi,
			mask,
			node,
			locked: rust2_c::keys::types(abi, &classes),
			classes,
			module: String::new(),
			modules: BTreeMap::new(),
			uses_str_ref: false,
			uses_bytes_ref: false,
			payload: "T",
		}
	}
	/// A C name without the prefix.
	pub fn bare<'n>(&self, c: &'n str) -> &'n str {
		&c[self.abi.prefix.len() + 1..]
	}

	/// `text`, a function's docs without its sections, then its `# Errors`, naming the
	/// error its `Err` holds, and its `# Panics` as when it aborts.
	pub fn function_docs(&mut self, function: &Function, text: String) -> String {
		let sections = doc::sections(&function.docs);
		let mut text = text.trim().to_string();
		if let Some(errors) = &sections.errors {
			let what = match &function.err {
				Some(err) => format!("Its `Err` holds a `{}`: ", self.tt(err)),
				None => String::new(),
			};
			let _ = write!(text, "\n\n# Errors\n\n{what}{errors}");
		}
		if let Some(panics) = &sections.panics {
			let _ = write!(text, "\n\n# Aborts\n\n{panics}");
		}
		text.trim().to_string()
	}

	/// Where `target` is, if TypeScript has it: its module, the module's name for it, and
	/// the name a caller writes, who imports a type's module as the type's name. A variant is
	/// a tag of its union, which no declaration names.
	/// None where the binding lacks it, as for an item off the web's target.
	pub fn link(&self, target: doc::Target<'_>) -> Option<(String, String, String)> {
		let abi = self.abi;
		let api = abi.api;
		let on = |owner: doc::Owner| match owner {
			doc::Owner::Record(i) => api.records[i].on,
			doc::Owner::Enum(i) => api.enums[i].on,
			doc::Owner::Object(i) => api.objects[i].on,
			doc::Owner::Callback(i) => api.callbacks[i].on,
		};
		let here = match target {
			doc::Target::Record(i) | doc::Target::Field(i, _) => self.here(on(doc::Owner::Record(i))),
			doc::Target::Enum(i) => self.here(on(doc::Owner::Enum(i))),
			doc::Target::Variant(i, v) => self.here(on(doc::Owner::Enum(i))) && self.here(api.enums[i].variants[v].on),
			doc::Target::Object(i) => self.here(on(doc::Owner::Object(i))),
			doc::Target::Callback(i) => self.here(on(doc::Owner::Callback(i))),
			doc::Target::Constant(c) => self.here(c.on),
			doc::Target::Function(of, f) => self.here(f.on) && of.is_none_or(|of| self.here(on(of))),
		};
		if !here {
			return None;
		}
		let owner = |owner: doc::Owner| self.class(&abi.owner_c_name(owner));
		let ty = |of: doc::Owner| {
			let class = owner(of);
			(class.clone(), class.clone(), class)
		};
		Some(match target {
			doc::Target::Record(i) => ty(doc::Owner::Record(i)),
			doc::Target::Enum(i) => ty(doc::Owner::Enum(i)),
			doc::Target::Object(i) => ty(doc::Owner::Object(i)),
			doc::Target::Callback(i) => ty(doc::Owner::Callback(i)),
			doc::Target::Variant(i, v) => {
				let class = owner(doc::Owner::Enum(i));
				let tag = &abi.api.enums[i].variants[v].name;
				(class.clone(), class.clone(), format!("{class} \"{tag}\""))
			}
			doc::Target::Field(i, n) => {
				let class = owner(doc::Owner::Record(i));
				let field = format!("{class}.{}", field_names(&abi.api.records[i].fields)[n]);
				(class, field.clone(), field)
			}
			doc::Target::Constant(c) => {
				let name = self.locked.get(&format!("const {}", c.path.join("::")))?;
				("index".to_string(), name.clone(), name.clone())
			}
			doc::Target::Function(of, f) => {
				let member = self.locked.get(&rust2_c::keys::function_key(f))?;
				match of {
					// A callback's method is its interface's member, not an export.
					Some(of @ doc::Owner::Callback(_)) => {
						let class = owner(of);
						let member = format!("{class}.{member}");
						(class, member.clone(), member)
					}
					Some(of) => {
						let class = owner(of);
						(class.clone(), member.clone(), format!("{class}.{member}"))
					}
					None => ("index".to_string(), member.clone(), member.clone()),
				}
			}
		})
	}

	/// The TypeScript name of the C type `c`.
	pub fn class(&self, c: &str) -> String {
		self.classes.get(c).cloned().unwrap_or_else(|| pascal(self.bare(c)))
	}

	/// Whether an item on `on` is on the binding's target.
	pub fn here(&self, on: rust2_ir::ir::On) -> bool {
		on.0 & self.mask != 0
	}

	pub fn out(&mut self) -> &mut Module {
		self.modules.entry(self.module.clone()).or_default()
	}

	/// The type `name`, named in the module being written.
	pub fn named(&mut self, name: String) -> String {
		let module = self.module.clone();
		self.modules.entry(module).or_default().refs.insert(name.clone());
		name
	}

	// Types.

	/// The type accepted from JavaScript, including fields that cross both ways.
	pub fn tt(&mut self, ty: &Type) -> String {
		self.type_at(ty, Position::Shared)
	}

	pub fn type_at(&mut self, ty: &Type, position: Position) -> String {
		let abi = self.abi;
		match ty {
			Type::ValueFuture(output) => format!("Promise<{}>", self.resolved_t(output)),
			Type::Const(_) => unreachable!("a const argument is no value"),
			Type::Jni(_) => unreachable!("only Kotlin exports what takes a JNI value"),
			// An instance of the global constructor, which the module's runtime has: named
			// through `globalThis`, past an export of the name, with any type arguments its
			// constructor infers, as `Promise`'s `unknown`.
			Type::Js(class) => format!("InstanceType<typeof globalThis.{}>", class.name),
			Type::Unit => "void".to_string(),
			Type::Payload => self.payload.to_string(),
			Type::Bool => "boolean".to_string(),
			Type::NonZero(int) => format!("std.NonZero<{}>", self.tt(&Type::Int(*int))),
			Type::NonZeroU128 => "std.NonZero<std.u128>".to_string(),
			Type::NonZeroI128 => "std.NonZero<std.i128>".to_string(),
			Type::Int(Int::U64) => "std.u64".to_string(),
			Type::Int(Int::I64) => "std.i64".to_string(),
			// Node's targets hold a `usize` of 64 bits, past a safe integer.
			Type::Int(Int::Usize) if self.node => "std.u64".to_string(),
			Type::Int(Int::Isize) if self.node => "std.i64".to_string(),
			Type::F32 => "std.f32".to_string(),
			Type::F64 => "std.f64".to_string(),
			Type::Int(_) => "number".to_string(),
			Type::Char => "std.Char".to_string(),
			Type::U128 => "std.u128".to_string(),
			Type::I128 => "std.i128".to_string(),
			Type::Str | Type::String => "std.Str".to_string(),
			Type::Bytes => "std.Bytes".to_string(),
			Type::Slice | Type::Vec | Type::Array(_) => bytes_t(position),
			Type::Path | Type::PathBuf => "std.PathBuf".to_string(),
			Type::Duration => "std.Duration".to_string(),
			Type::SocketAddr(Family::Any) => "std.SocketAddr".to_string(),
			Type::SocketAddr(Family::V4) => "std.SocketAddrV4".to_string(),
			Type::SocketAddr(Family::V6) => "std.SocketAddrV6".to_string(),
			Type::IpAddr(Family::Any) => "std.IpAddr".to_string(),
			Type::IpAddr(Family::V4) => "std.Ipv4Addr".to_string(),
			Type::IpAddr(Family::V6) => "std.Ipv6Addr".to_string(),
			Type::List(..) if let Some(block) = ty.block() => match block {
				Type::Int(Int::U8) => bytes_t(position),
				_ => typed_array(block).to_string(),
			},
			Type::List(_, inner) if let Some(native) = self.native(ty) => match (native, &**inner) {
				(Native::Map, Type::Tuple(pair)) => format!(
					"Map<{}, {}>",
					self.type_at(&pair[0], position),
					self.type_at(&pair[1], position)
				),
				(_, inner) => format!("Set<{}>", self.type_at(inner, position)),
			},
			Type::List(_, inner) => {
				let inner = self.type_at(inner, position);
				match inner.contains(' ') {
					true => format!("({inner})[]"),
					false => format!("{inner}[]"),
				}
			}
			Type::Waker => "() => void".to_string(),
			Type::Reader => "std.Reader".to_string(),
			Type::Future | Type::PayloadFuture(false) => "Promise<unknown>".to_string(),
			Type::PayloadFuture(true) => format!("Promise<{}>", self.payload),
			Type::Option(inner) => {
				let none = match undefinable(inner) {
					true => "std.None",
					false => "undefined",
				};
				format!("{} | {none}", self.inner_t(inner, position))
			}
			Type::Result(ok, err) => {
				let ok_t = self.type_at(ok, position);
				format!("std.Result<{}, {}>", self.value(ok, &ok_t), self.err_t(err, position))
			}
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.type_at(inner, position),
			Type::Record(i) => self.named(self.class(&abi.record(*i))),
			Type::Enum(i) => self.named(self.class(&abi.enumeration(*i))),
			Type::Object(i) => self.named(self.class(&abi.object(*i))),
			Type::Callback(i, _) => self.named(self.class(&abi.callback(*i))),
			Type::Closure(closure) => {
				let params: Vec<String> = (closure.params.iter().enumerate())
					.map(|(n, p)| format!("a{n}: {}", self.cb_param_t(p)))
					.collect();
				let ok = match &closure.ok {
					Type::Unit => "void".to_string(),
					ok => self.tt(ok),
				};
				let ret = match &closure.err {
					Some(err) => format!(
						"std.Result<{}, {}>",
						self.value(&closure.ok, &ok),
						self.err_t(err, Position::Shared)
					),
					None => ok,
				};
				format!("({}) => {ret}", params.join(", "))
			}
			Type::Range(int) => {
				let int = self.tt(&Type::Int(*int));
				format!("{{ start: {int}; end: {int} }}")
			}
			Type::Bound(int) => {
				let int = self.tt(&Type::Int(*int));
				format!(
					"{{ readonly tag: \"Included\"; readonly _0: {int} }} | {{ readonly tag: \"Excluded\"; readonly _0: {int} }} | {{ readonly tag: \"Unbounded\" }}"
				)
			}
			Type::Bounds(int) => {
				let bound = self.tt(&Type::Bound(*int));
				format!("{{ start: {bound}; end: {bound} }}")
			}
			Type::Tuple(elements) => {
				let elements: Vec<String> = elements.iter().map(|e| self.type_at(e, position)).collect();
				format!("[{}]", elements.join(", "))
			}
		}
	}

	/// The TypeScript type of a callback or closure parameter: a refable object lent as `&T`
	/// or `&mut T` crosses as `std.Ref<T>` or `std.RefMut<T>` so the callback cannot move it.
	pub fn cb_param_t(&mut self, ty: &Type) -> String {
		if let Type::Ref(m, inner) = ty
			&& let Type::Object(i) = **inner
			&& self.abi.refable(i)
		{
			return self.ref_t(*m, &Lent::Object(i));
		}
		self.tt(ty)
	}

	/// `DeepReadonly` of a non-opaque record or data enum, else its ordinary TypeScript type.
	pub fn readonly_t(&mut self, ty: &Type) -> String {
		match ty {
			Type::Record(i) if self.abi.api.records[*i].opaque.is_none() => {
				format!("std.DeepReadonly<{}>", self.tt(ty))
			}
			Type::Enum(i) if !self.abi.api.enums[*i].plain() => {
				format!("std.DeepReadonly<{}>", self.tt(ty))
			}
			_ => self.tt(ty),
		}
	}

	/// The inner referent type of a value `std.Ref<...>` or `std.RefMut<...>`, keeping
	/// Nominal Rust ABI tag for a non-Object borrow referent type `ty`, keyed by exact Rust type
	/// so structurally compatible TS types (`number` for `u8`/`u32`, field-compatible records,
	/// distinct container types) can never cross as mismatched `std_ref` pointers.
	pub fn rust_tag(&self, ty: &Type) -> String {
		match ty {
			Type::Bool => "bool".to_string(),
			Type::Char => "char".to_string(),
			Type::Int(i) => i.rust().to_string(),
			Type::F32 => "f32".to_string(),
			Type::F64 => "f64".to_string(),
			Type::U128 => "u128".to_string(),
			Type::I128 => "i128".to_string(),
			Type::Str => "str".to_string(),
			Type::String => "String".to_string(),
			Type::Bytes => "Bytes".to_string(),
			Type::Slice => "[u8]".to_string(),
			Type::Array(n) => format!("[u8; {n}]"),
			Type::Record(i) => self.abi.record(*i),
			Type::Enum(i) => self.abi.enumeration(*i),
			Type::Object(i) => self.abi.object(*i),
			_ => self.abi.value_stem(ty),
		}
	}

	/// Runtime ABI tag checked by `rt.refPut`/`rt.viewPutRef` for `lent`.
	pub fn ref_tag(&self, lent: &Lent) -> String {
		match lent {
			Lent::Bytes => "bytes".to_string(),
			Lent::Str => "str".to_string(),
			Lent::Object(i) => self.abi.object(*i),
			Lent::Value(ty) => self.abi.value_stem(ty),
		}
	}

	/// The element type of a borrowed slice `&[item]` / `&mut [item]`, nominally branded by
	/// Rust type unless `item` is already a nominally branded object handle.
	pub fn slice_elem_t(&mut self, item: &Type, mut_ref: bool) -> String {
		if matches!(item, Type::Object(_)) {
			return self.tt(item);
		}
		let elem = if mut_ref { self.tt(item) } else { self.readonly_t(item) };
		let tag = self.rust_tag(item);
		format!("std.Tagged<{elem}, \"{tag}\">")
	}

	/// The TypeScript referent type inside `std.Ref<...>` / `std.RefMut<...>` for a Rust value
	/// borrow `Lent::Value(ty)`: nominally tagged by exact Rust type so structurally compatible
	/// TS types (`u8` vs `u32`, records with matching fields, `&[u8; N]` vs `&Vec<u8>` vs
	/// `&Bytes`) never cross as mismatched `std_ref` pointers.
	pub fn value_ref_inner_t(&mut self, ty: &Type, mut_ref: bool) -> String {
		match ty {
			Type::Array(n) => format!("std.FixedArray<std.Tagged<number, \"u8\">, {n}>"),
			Type::List(Collection::Array(n), item) => {
				let elem = self.slice_elem_t(item, mut_ref);
				format!("std.FixedArray<{elem}, {n}>")
			}
			_ => {
				let inner = if mut_ref { self.tt(ty) } else { self.readonly_t(ty) };
				let tag = self.rust_tag(ty);
				format!("std.Tagged<{inner}, \"{tag}\">")
			}
		}
	}

	/// The TypeScript type of a checked borrow of `lent` with mutability `m`.
	pub fn ref_t(&mut self, m: Mutability, lent: &Lent) -> String {
		match (m, lent) {
			(Mutability::Not, Lent::Bytes) => {
				self.uses_bytes_ref = true;
				"std.ReadonlyBytes".to_string()
			}
			(Mutability::Not, Lent::Str) => {
				self.uses_str_ref = true;
				"std.StrRef".to_string()
			}
			(Mutability::Not, Lent::Object(i)) => {
				let name = self.named(self.class(&self.abi.object(*i)));
				format!("std.Ref<{name}>")
			}
			(Mutability::Mut, Lent::Object(i)) => {
				let name = self.named(self.class(&self.abi.object(*i)));
				format!("std.RefMut<{name}>")
			}
			(Mutability::Not, Lent::Value(Type::List(Collection::Slice, item))) => {
				let item = self.slice_elem_t(item, false);
				format!("std.Slice<{item}>")
			}
			(Mutability::Mut, Lent::Value(Type::List(Collection::Slice, item))) => {
				let item = self.slice_elem_t(item, true);
				format!("std.SliceMut<{item}>")
			}
			(Mutability::Not, Lent::Value(ty)) => {
				let inner = self.value_ref_inner_t(ty, false);
				format!("std.Ref<{inner}>")
			}
			(Mutability::Mut, Lent::Value(ty)) => {
				let inner = self.value_ref_inner_t(ty, true);
				format!("std.RefMut<{inner}>")
			}
			(Mutability::Mut, Lent::Bytes) => {
				self.uses_bytes_ref = true;
				"std.BytesRefMut".to_string()
			}
			(Mutability::Mut, Lent::Str) => {
				self.uses_str_ref = true;
				"std.StrRefMut".to_string()
			}
		}
	}

	/// The disposable TypeScript type returned by an owning value-node conversion (`asRef`/`asMut`/`intoRef`/`intoMut`).
	pub fn owned_ref_t(&mut self, m: Mutability, ty: &Type) -> String {
		match (m, ty) {
			(Mutability::Not, Type::List(Collection::Slice, item)) => {
				let item = self.slice_elem_t(item, false);
				format!("std.OwnedSlice<{item}>")
			}
			(Mutability::Not, _) => {
				let inner = self.value_ref_inner_t(ty, false);
				format!("std.OwnedRef<{inner}>")
			}
			(Mutability::Mut, _) => {
				let inner = self.value_ref_inner_t(ty, true);
				format!("std.OwnedRefMut<{inner}>")
			}
		}
	}

	/// The TypeScript parameter type of a non-escaping tagged `Ty::View` argument, accepting
	/// both a direct JS value and an existing checked borrow in a single signature.
	pub fn view_param_t(&mut self, inner: &Type) -> String {
		match inner {
			Type::Str => {
				self.uses_str_ref = true;
				"std.Str | std.StrRef".to_string()
			}
			Type::Slice => {
				self.uses_bytes_ref = true;
				"Uint8Array | std.Bytes | std.ReadonlyBytes".to_string()
			}
			Type::Record(_) => {
				let ro = self.readonly_t(inner);
				let r = self.ref_t(Mutability::Not, &Lent::Value(inner.clone()));
				format!("{ro} | {r}")
			}
			Type::List(Collection::Slice, _) if let Some(block) = inner.block() => {
				let s = self.ref_t(Mutability::Not, &Lent::Value(inner.clone()));
				format!("{} | {s}", typed_array(block))
			}
			Type::List(Collection::Slice, item) => {
				let ro = self.readonly_t(item);
				let elem = match ro.contains(' ') {
					true => format!("({ro})"),
					false => ro,
				};
				let s = self.ref_t(Mutability::Not, &Lent::Value(inner.clone()));
				format!("readonly {elem}[] | {s}")
			}
			other => unreachable!("unsupported Ty::View inner type: {other:?}"),
		}
	}

	/// The TypeScript type of a returned borrow `back`.
	pub fn back_t(&mut self, back: &Back) -> String {
		let t = self.ref_t(back.m, &back.lent);
		match back.optional {
			true => format!("{t} | undefined"),
			false => t,
		}
	}

	/// The TypeScript type of `ty` inside an `Option`: an `Option` there is a `std.Option`,
	/// as a nullable of a nullable would merge their `None`s.
	pub fn inner_t(&mut self, ty: &Type, position: Position) -> String {
		match ty.base() {
			Type::Option(inner) => format!("std.Option<{}>", self.type_at(inner, position)),
			_ => self.type_at(ty, position),
		}
	}

	/// The TypeScript type of a `Result`'s error `err`: `std.UnitError` for `()`.
	pub fn err_t(&mut self, err: &Type, position: Position) -> String {
		match err {
			Type::Unit => "std.UnitError".to_string(),
			err => self.type_at(err, position),
		}
	}

	/// The type of a value `tt` gave `ty` as `t`: `undefined` for `()`, which is `void` returned.
	pub fn value(&mut self, ty: &Type, t: &str) -> String {
		match ty {
			Type::Unit => "undefined".to_string(),
			_ => t.to_string(),
		}
	}

	/// What `ty` crosses as if a hash collection held as a `Map` or `Set`.
	pub fn native(&self, ty: &Type) -> Option<Native> {
		native(ty, self.node)
	}

	/// Start the module of the type `name`, writing its declaration.
	pub fn start(&mut self, name: &str, declaration: String) {
		self.module = name.to_string();
		let module = self.out();
		module.exports.insert(name.to_string());
		module.body.push_str(&declaration);
	}

	/// JavaScript can wake and drop a returned waker. A parameter takes a function.
	pub fn returned_t(&mut self, ty: &Type) -> String {
		match ty {
			Type::Waker => "std.Waker".to_string(),
			ty if lends(ty) => "std.Bytes".to_string(),
			Type::Option(inner) if lends(inner) => "std.Bytes | undefined".to_string(),
			_ => self.type_at(ty, Position::Output),
		}
	}

	/// The TypeScript type a promise of a future of a value of `output` resolves to: a
	/// `std.Result` for a `Result`.
	pub fn resolved_t(&mut self, output: &FutureOutput) -> String {
		let ok_t = self.param_t(&output.ok);
		match &output.err {
			Some(err) => {
				let err_t = self.err_t(err, Position::Shared);
				format!("std.Result<{}, {err_t}>", self.value(&output.ok, &ok_t))
			}
			None => ok_t,
		}
	}

	/// The TypeScript type of a parameter: bytes may also be a `std.Bytes` a call returned,
	/// which passes back with no copy.
	pub fn param_t(&mut self, ty: &Type) -> String {
		match ty {
			ty if lends(ty) => "Uint8Array | std.Bytes".to_string(),
			Type::Option(inner) if lends(inner.base()) => "Uint8Array | std.Bytes | undefined".to_string(),
			Type::Box(inner) | Type::Ref(_, inner) => self.param_t(inner),
			_ => self.tt(ty),
		}
	}

	pub fn callback(&mut self, i: usize) {
		let abi = self.abi;
		let callback = &abi.api.callbacks[i];
		if !self.here(callback.on) {
			return;
		}
		let c = abi.callback(i);
		let name = self.class(&c);
		let rust = callback.path.join("::");
		self.module = name.clone();
		let mut members = Vec::new();
		for (method, member) in callback.methods.iter().zip(method_names(&callback.methods)) {
			rust2_c::keys::function(&mut self.locked, method, &member);
			let names = abi::distinct(&method.params, param_name, |_| false);
			let params: Vec<String> = (method.params.iter().zip(names))
				.map(|(p, name)| format!("{name}: {}", self.cb_param_t(&p.ty)))
				.collect();
			let ok = self.tt(&method.ok);
			members.push(format!(
				"{}\t{member}({}): {ok};\n",
				docs(
					&self.function_docs(method, doc::sections(&method.docs).body),
					method.deprecated.as_deref(),
					"\t"
				),
				params.join(", ")
			));
		}
		members.push(
			"\t/** Called once Rust drops this implementation, to free what it holds. */\n\tclose?(): void;\n"
				.to_string(),
		);
		let text = format!("{rust}: implemented in JavaScript.\n\n{}", callback.docs);
		self.start(
			&name,
			format!(
				"{}export interface {name} {{\n{}}}\n\n",
				docs(&text, callback.deprecated.as_deref(), ""),
				members.join("\n")
			),
		);
	}
	/// The name each of `functions` takes as a member of `owner` (whose IR type is
	/// `owner_ty`) if it has one, or at the top level, apart from each other and from what
	/// `taken` holds, as [`abi::named`] keeps a scope's: a constant's in upper case, and each
	/// other's in camel case. One not on this target takes none.
	pub fn names(
		&self,
		functions: &[Function],
		(owner, owner_ty): (Option<&Ty>, Option<&Type>),
		taken: impl Fn(&str) -> bool,
	) -> Vec<String> {
		let abi = self.abi;
		let (rust, spelled): (Vec<String>, Vec<String>) = (functions.iter())
			.map(|function| {
				let export = match (owner.zip(owner_ty)).and_then(|(owner, ty)| abi.handed_back(function, owner, ty)) {
					Some((_, export, _)) => export,
					None => abi.export(function, owner),
				};
				let own = abi::owner_method_name(owner, &export.named);
				// Named as Rust's path is, whatever C's clashes rename.
				let rust = own.unwrap_or_else(|| self.bare(&export.named)).to_string();
				let base = match function.access {
					Access::Const => abi::snake(&rust).to_uppercase(),
					_ => camel(&rust),
				};
				match self.here(function.on) {
					true => (rust, base),
					false => (String::new(), String::new()),
				}
			})
			.unzip();
		let rust: Vec<&str> = rust.iter().map(String::as_str).collect();
		let own = |rust: &str, name: &str| name == rust || abi::snake(name) == rust;
		abi::named(
			&rust,
			spelled,
			own,
			|_, name| !name.is_empty() && taken(name),
			abi::underscored,
		)
	}
}
/// Whether a direct return lends bytes. Inside values only `bytes::Bytes` lends.
pub fn lends(ty: &Type) -> bool {
	matches!(ty, Type::Slice | Type::Vec | Type::Bytes)
}

/// Whether a value of `ty` is `undefined`, `()`, so its `Option` keeps `None` apart as
/// `std.None`. An `Option` inside another is a `std.Option` instead, as [`nested`] says.
pub fn undefinable(ty: &Type) -> bool {
	matches!(ty.base(), Type::Unit)
}

/// The `None` of an `Option<ty>`: `std.None` where `ty` is `undefined`, else `undefined`.
pub fn none_of(ty: &Type) -> &'static str {
	match undefinable(ty) {
		true => "std.None",
		false => "undefined",
	}
}

/// Where `ty` is what an `Option` holds and an `Option<T>` itself, which crosses as a
/// `std.Option<T>`: its `T`.
pub fn nested(ty: &Type) -> Option<&Type> {
	match ty.base() {
		Type::Option(inner) => Some(inner),
		_ => None,
	}
}

/// What `ty` crosses as if a hash collection held as a `Map` or `Set`, whose `SameValueZero`
/// is Rust's `Eq` for its key: a `boolean` or a number. A key held as an object keeps the
/// list, as `SameValueZero` compares an object by identity: a `std.Str`, a `std.Char`, and a
/// 64-bit integer's limbs past 2^53, a pointer-sized one's too where `p64` holds it as one.
pub fn native(ty: &Type, p64: bool) -> Option<Native> {
	let Type::List(collection, inner) = ty else {
		return None;
	};
	match rust2_c::abi::native_key(collection, inner, false)? {
		Type::Char | Type::Int(Int::U64 | Int::I64) => None,
		Type::Int(Int::Usize | Int::Isize) if p64 => None,
		_ => Some(match collection {
			Collection::HashMap => Native::Map,
			_ => Native::Set,
		}),
	}
}

/// What a hash collection [`native`] crosses as.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Native {
	Map,
	Set,
}

impl Native {
	/// The JavaScript class.
	pub fn class(self) -> &'static str {
		match self {
			Native::Map => "Map",
			Native::Set => "Set",
		}
	}
}

/// The typed array holding a block's elements exactly.
pub fn typed_array(elem: &Type) -> &'static str {
	match elem {
		Type::Int(Int::U8) => "Uint8Array",
		Type::Int(Int::U16) => "Uint16Array",
		Type::Int(Int::U32) => "Uint32Array",
		Type::Int(Int::U64) => "BigUint64Array",
		Type::Int(Int::I8) => "Int8Array",
		Type::Int(Int::I16) => "Int16Array",
		Type::Int(Int::I32) => "Int32Array",
		Type::Int(Int::I64) => "BigInt64Array",
		Type::F32 => "Float32Array",
		Type::F64 => "Float64Array",
		other => unreachable!("{other:?} is no block"),
	}
}

/// The names of a record's fields, each a field's, kept apart as [`abi::named`] keeps them,
/// by an [`abi::numbered`] step: `foo` and `foo_`, both `foo` in camel case, are `foo` and
/// `foo2` in either order.
pub fn field_names(fields: &[rust2_ir::ir::Field]) -> Vec<String> {
	let rust: Vec<&str> = fields.iter().map(|f| f.name.as_str()).collect();
	let spelled = rust.iter().map(|name| camel(name)).collect();
	abi::named(
		&rust,
		spelled,
		|rust, name| abi::snake(name) == rust,
		|_, _| false,
		abi::numbered,
	)
}

/// The names of a data enum variant's fields: a record's, but `tag$` for one named `tag`,
/// which names the variant.
pub fn variant_fields(fields: &[rust2_ir::ir::Field]) -> Vec<String> {
	let rust: Vec<&str> = fields.iter().map(|f| f.name.as_str()).collect();
	let spelled = (rust.iter())
		.map(|name| match camel(name) {
			name if name == "tag" => "tag$".to_string(),
			name => name,
		})
		.collect();
	abi::named(
		&rust,
		spelled,
		|rust, name| abi::snake(name) == rust,
		|_, _| false,
		abi::numbered,
	)
}

/// A parameter's name: in camel case, with `_` appended if a reserved word.
pub fn param_name(name: &str) -> String {
	let name = camel(name);
	match RESERVED.contains(&name.as_str()) {
		true => format!("{name}_"),
		false => name,
	}
}

/// JSDoc holding `docs`, each line indented by `indent`, or nothing for none, then
/// `@deprecated` with its note where `deprecated` has one.
pub fn docs(docs: &str, deprecated: Option<&str>, indent: &str) -> String {
	let docs = match deprecated {
		Some(note) => format!("{docs}\n\n@deprecated {note}"),
		None => docs.to_string(),
	};
	let docs = docs.trim();
	if docs.is_empty() {
		return String::new();
	}
	let lines: String = (docs.lines())
		.map(|line| match line.is_empty() {
			true => format!("{indent} *\n"),
			false => format!("{indent} * {}\n", line.replace("*/", "* /")),
		})
		.collect();
	format!("{indent}/**\n{lines}{indent} */\n")
}
/// A constant's local name in `index.ts`: its own, but `URL`'s, which would shadow the global
/// `load` takes the module's URL by, so it is exported from `URL$`. Bundlers find the
/// module by `new URL(...)` written so, which `globalThis.URL` would hide from them.
pub fn constant_local(name: &str) -> String {
	match name {
		"URL" => format!("{name}$"),
		_ => name.to_string(),
	}
}

/// The names of a trait's methods, one scope's, in camel case as [`abi::named`] keeps them
/// apart, each with `$` appended if a reserved word or `close`.
pub fn method_names(methods: &[Function]) -> Vec<String> {
	// `close` is the hook Rust calls once it drops an implementation. `std`, reserved for the
	// `@rust2/std` import a local would shadow, stays as it is: a member never shadows it.
	let escape = |name: &str| match (RESERVED.contains(&name) && name != "std") || name == "close" {
		true => format!("{name}$"),
		false => name.to_string(),
	};
	let rust: Vec<&str> = methods.iter().map(|method| method.name()).collect();
	let spelled = rust.iter().map(|name| escape(&camel(name))).collect();
	let own = |rust: &str, name: &str| abi::snake(name.trim_end_matches('$')) == rust;
	let step = |name: &str, n: usize| escape(&abi::underscored(name.trim_end_matches('$'), n));
	abi::named(&rust, spelled, own, |_, _| false, step)
}
