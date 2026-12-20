//! TypeScript over the C ABI for Web and Node, including the shared @rust2/std package.

mod javascript;
#[cfg(test)]
mod test;

pub use javascript::emit as javascript;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::hash::Hasher;

use rust2_c::abi::{self, Abi, Back, Lent, Sig, Ty, pascal};
use rust2_c::doc;
use rust2_c::glue::{rs, std_version};
use rust2_c::header::{camel, indent, strip_refs};
use rust2_ir::ir::{
	Access, Closure, Collection, Family, Function, FutureOutput, Int, Literal, Mutability, Receiver, Type,
};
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
fn seal(contract: u64, files: &mut [(String, String)], glue: &mut String, runtimes: &[&str]) {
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
const RESERVED: &[&str] = &[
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

/// Only lifted values guarantee a private copy. Parameters and shared declarations accept either backing.
#[derive(Clone, Copy)]
enum Position {
	Shared,
	Output,
}

fn bytes_t(position: Position) -> String {
	match position {
		Position::Shared => "Uint8Array".to_string(),
		Position::Output => "Uint8Array<ArrayBuffer>".to_string(),
	}
}

/// Who holds a buffer written into a call's scratch memory.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Write {
	/// A callback returns an owner immediately.
	Return,
	/// A parameter gives Rust an owner after all arguments have been checked.
	Argument,
	/// A list item or shared receiver keeps its owner throughout the call.
	Read,
	/// A mutable receiver frees the old value only on success, so give it a plain view.
	View,
	/// An inline field follows the containing writer's caller.
	Field,
}

impl Write {
	fn share(self) -> &'static str {
		match self {
			Self::Return | Self::View => "",
			Self::Argument => ", true",
			Self::Read => ", false",
			Self::Field => ", share",
		}
	}
}

/// How a C value crosses a wasm call: as one scalar, or through a pointer to its memory.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Wasm {
	I32,
	I64,
	F32,
	F64,
}

/// How a C value crosses a call between Node's TypeScript and its addon.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cross {
	/// Nothing, as `void`.
	Void,
	/// A number: an integer of at most 32 bits, a `bool`, a `char`, or a C enum.
	Number,
	/// A `bigint`: a 64-bit integer the runtime passes.
	Big,
	/// A `std.u64` or `std.i64`: a number while a safe integer, its limbs past that.
	Wide,
	/// A handle or a future's, by its id in the addon's table of addresses, which a call
	/// holds: a closed handle's id is -1.
	Handle,
	/// The data of what JavaScript implements: its token, a number.
	Token,
	/// A function's address, as a `bigint`.
	Raw,
	/// A pointer into the memory the addon lends the TypeScript, by its offset there.
	Offset,
	/// A struct, through a copy at an offset in that memory; returned, through a pointer
	/// the TypeScript passes first.
	Copy,
	/// A float, through memory as a struct is, which keeps a NaN's bits.
	Float,
	/// A struct of one scalar, as that scalar: a number.
	OneNumber,
	/// A struct of one 64-bit scalar, as a `bigint`.
	OneBig,
}

/// A C function as Node's TypeScript and addon pass it: each parameter's C type and how it
/// crosses, then the return's.
#[derive(Clone, Debug)]
pub struct NodeSig {
	pub params: Vec<(Ty, Cross)>,
	pub ret: (Ty, Cross),
	/// The type each handle parameter is of, by name, which its error once closed names.
	pub names: Vec<String>,
	/// What a failed check's error names the call by: its TypeScript member.
	pub what: String,
	/// Whether it waits on nothing JavaScript serves, so the addon runs it at once.
	pub direct: bool,
}

/// A C type's size and alignment on wasm32.
#[derive(Clone, Copy, Debug)]
struct Layout {
	size: u32,
	align: u32,
}

fn round(n: u32, align: u32) -> u32 {
	n.div_ceil(align) * align
}

/// Platform inputs to the shared linear-memory generator.
pub struct Binding<'a> {
	/// The API targets this binding serves, one bit each.
	pub mask: u64,
	/// The binding's rt.ts module.
	pub runtime: String,
	/// Native runtime sources included in the glue contract.
	pub runtimes: &'a [&'a str],
	/// How the native side builds the generated imports and tables.
	pub mode: Mode<'a>,
}

/// The platform-specific glue builder for a binding.
pub enum Mode<'a> {
	/// Web glue takes the C namespace and the generated Rust imports.
	Web {
		target: &'a str,
		glue: &'a dyn Fn(&str, &str) -> String,
	},
	/// The addon also needs the calls across the Node-API boundary.
	Node(fn(NodeGlue<'_>) -> String),
}

/// The generated code and tables the Node-API addon wraps.
pub struct NodeGlue<'a> {
	pub prefix: &'a str,
	pub space: &'a str,
	pub rust: &'a str,
	pub calls: &'a BTreeMap<String, NodeSig>,
	pub externs: &'a BTreeMap<String, NodeSig>,
	pub frees: &'a BTreeSet<String>,
	pub kinds: &'a [String],
	pub handles: &'a BTreeMap<String, usize>,
}

/// Each exported type's name, by its C name.
fn classes(abi: &Abi<'_>) -> HashMap<String, String> {
	let ranges: BTreeSet<String> = (abi.ranges.keys())
		.map(|c| pascal(&c[abi.prefix.len() + 1..]))
		.collect();
	let taken = |name: &str| TAKEN.contains(&name) || ranges.contains(name);
	abi.classes(|_| (String::new(), 0), taken)
}

/// The targets of `mask`, by their indices among the API's.
fn indices(mask: u64) -> Vec<String> {
	(0..64).filter(|i| mask >> i & 1 == 1).map(|i| i.to_string()).collect()
}

/// Emit the binding and seal its native glue together with its TypeScript.
pub fn emit(abi: &Abi<'_>, facade: &Package, contract: u64, binding: Binding<'_>) -> Result<Output, String> {
	let Binding {
		mask,
		runtime,
		runtimes,
		mode,
	} = binding;
	let node = matches!(mode, Mode::Node(_));
	let packages = &facade.name;
	let mut g = Gen {
		abi,
		mask,
		node,
		space: abi.space(if node { "node" } else { "web" }),
		calls: BTreeMap::new(),
		externs: BTreeMap::new(),
		frees: BTreeSet::new(),
		kind_frees: Vec::new(),
		handle_frees: BTreeMap::new(),
		framed: true,
		holding: false,
		payload: "T",
		classes: classes(abi),
		module: String::new(),
		modules: BTreeMap::new(),
		helpers: BTreeMap::new(),
		readers: HashMap::new(),
		writers: HashMap::new(),
		imports: BTreeMap::new(),
		rust: String::new(),
		relays: Vec::new(),
		trampolines: Vec::new(),
		names: BTreeMap::new(),
		locked: BTreeMap::new(),
		errors: Vec::new(),
		wrapped: BTreeSet::new(),
		hosts: HashMap::new(),
		holders: BTreeMap::new(),
		uses_str_ref: false,
		uses_bytes_ref: false,
	};
	g.locked = rust2_c::keys::types(abi, &g.classes);
	g.items();
	if !g.errors.is_empty() {
		return Err(g.errors.join("\n"));
	}
	let p = &abi.prefix;
	let space = g.space.clone();
	let mut files = Vec::new();
	files.push(("rt.ts".to_string(), runtime));
	// The glue's helpers, which the modules import whole.
	let refs = g.modules.remove("glue").map(|m| m.refs).unwrap_or_default();
	let mut body = String::new();
	for code in g.helpers.values() {
		body.push_str(code);
	}
	// What the module imports from `rust2` for what JavaScript implements.
	let imports: Vec<String> = g
		.imports
		.iter()
		.map(|(name, code)| format!("\t{name}: {code},"))
		.collect();
	let _ = write!(
		body,
		"/** What the module imports for what JavaScript implements. */\nexport const imports = {{\n{}\n}};\n",
		imports.join("\n")
	);
	let glue = format!(
		"// Generated by rust2-ffi: what the modules of the pub API of {packages} share. Do not edit.\n\n{}{}\n{body}",
		module_imports(&body),
		type_imports(&refs, "glue")
	);
	files.push(("glue.ts".to_string(), glue));
	// Each module's local name of each export it renames, which its own links name.
	let locals: HashMap<String, HashMap<String, String>> = (g.modules.iter())
		.map(|(name, module)| {
			let locals = (module.renames.iter()).map(|(local, export)| (export.clone(), local.clone()));
			(name.clone(), locals.collect())
		})
		.collect();
	let mut index = g.modules.remove("index").unwrap_or_default();
	let what = match mode {
		Mode::Node(_) => "for Node",
		Mode::Web { .. } => "for the web",
	};
	let mut out = format!(
		"// Generated by rust2-ffi: TypeScript over the C ABI of the pub API of {packages}, {what}. Do not edit.\n\n\
		import * as rt from \"./rt.ts\";\n\
		import * as g from \"./glue.ts\";\n"
	);
	if uses(&index.body, "std.") {
		out.push_str(&std_import());
	}
	out.push_str(&type_imports(&index.refs, "index"));
	if !index.renames.is_empty() {
		let renames: Vec<String> = (index.renames.iter())
			.map(|(local, name)| format!("{local} as {name}"))
			.collect();
		let _ = writeln!(index.body, "export {{ {} }};", renames.join(", "));
	}
	let std_abi = rust2_c::glue::STD_ABI;
	// Each C name is an identifier, which keys an object unquoted.
	let holders = match g.holders.is_empty() {
		true => String::new(),
		false => {
			let entries: Vec<String> = (g.holders.iter())
				.map(|(c, holder)| format!("{c}: \"{holder}\""))
				.collect();
			format!(" {} ", entries.join(", "))
		}
	};
	let _ = match mode {
		Mode::Node(_) => write!(
			out,
			"\n/**\n * Load the Node-API addon `cargo build --features node` made of the crate this binding was\n * generated with, from `path`, before any other call, and check that it was built with this\n * binding. By default it is `{p}.node` beside this module, as the package holds it. Node,\n * Bun, and Deno load it.\n */\nexport function load(path: string | URL = new URL(\"./{p}.node\", import.meta.url)): Promise<void> {{\n\treturn rt.load(path, {{ prefix: \"{p}\", space: \"{space}\", file: \"index.ts\", contract: 0x{contract:016x}n, glue: 0x{GLUE}n, stdAbi: {std_abi}, targets: [{}], imports: g.imports }});\n}}\n\n{}",
			indices(mask).join(", "),
			index.body
		),
		Mode::Web { target, .. } => write!(
			out,
			"import * as host$ from \"./host.ts\";\n\n/**\n * Compile and instantiate the module `cargo build --target {target} --features web` made of\n * the crate this binding was generated with, from `source`, before any other call: its\n * bytes, a `Response` such as `fetch` gives, a compiled `WebAssembly.Module`, or its URL.\n * By default it is `{p}.wasm` beside this module, as the package holds it, whose URL Vite\n * and webpack follow into the bundle. A runtime with source phase imports passes\n * `import source module from \"<package>/{p}.wasm\"`.\n */\nexport function load(source: rt.Source = new URL(\"./{p}.wasm\", import.meta.url)): Promise<void> {{\n\treturn rt.load(source, {{ prefix: \"{p}\", space: \"{space}\", file: \"index.ts\", contract: 0x{contract:016x}n, glue: 0x{GLUE}n, stdAbi: {std_abi}, targets: [{}], imports: g.imports, host: host$.imports, holders: {{{holders}}} }});\n}}\n\n/**\n * Tear down the loaded module, as after a panic aborted it, so `load` may load it again: every\n * object, `std.Bytes`, and `std.Waker` it returned throws once used, and each pending call\n * rejects. It throws while a call into the module, or out of it into JavaScript, runs, and\n * an `AggregateError` once the module is torn down if a host module failed to free what Rust\n * held.\n */\nexport function unload(): void {{\n\trt.unload();\n}}\n\n{}",
			indices(mask).join(", "),
			index.body
		),
	};
	files.push(("index.ts".to_string(), trim(out)));
	for (name, module) in std::mem::take(&mut g.modules) {
		let mut out = format!(
			"// Generated by rust2-ffi: TypeScript over the C ABI of the pub API of {packages}, {what}. Do not edit.\n\n{}",
			module_imports(&module.body)
		);
		out.push_str(&type_imports(&module.refs, &name));
		out.push('\n');
		out.push_str(&module.body);
		if !module.renames.is_empty() {
			let renames: Vec<String> = (module.renames.iter())
				.map(|(local, name)| format!("{local} as {name}"))
				.collect();
			let _ = writeln!(out, "export {{ {} }};", renames.join(", "));
		}
		files.push((format!("{name}.ts"), trim(out)));
	}
	// Each link once every name is final.
	let mut namespaces = HashMap::new();
	for (name, ts) in &mut files {
		let module = name.strip_suffix(".ts").unwrap_or(name);
		// A link names its own module's item as the module does, and another module's
		// through a type-only import of that module as a namespace, `<module>$`, which reaches
		// every export whether or not the module's code names it; either shows the name a
		// caller writes.
		let mut spaces = BTreeSet::new();
		let linked = doc::links(ts, abi, |link| {
			let (home, local, shown) = g.link(link.target)?;
			let target = match home == module {
				// A renamed export is its local name in its own module, where the export binds
				// no name: `URL$`, not the global `URL`.
				true => {
					let (head, rest) = local.split_once('.').map_or((&local[..], ""), |(h, r)| (h, r));
					match locals.get(module).and_then(|l| l.get(head)) {
						Some(own) if rest.is_empty() => own.clone(),
						Some(own) => format!("{own}.{rest}"),
						None => local,
					}
				}
				false => {
					let target = format!("{home}$.{local}");
					spaces.insert(home);
					target
				}
			};
			Some(match link.text.unwrap_or(&shown) {
				text if text == target => format!("{{@link {target}}}"),
				text => format!("{{@link {target} | {text}}}"),
			})
		});
		let imports: String = (spaces.iter())
			.map(|space| format!("import type * as {space}$ from \"./{space}.ts\";\n"))
			.collect();
		// After the header's line.
		let at = linked.find('\n').map_or(0, |at| at + 1);
		*ts = format!("{}{imports}{}", &linked[..at], &linked[at..]);
		if !imports.is_empty() {
			namespaces.insert(name.clone(), imports.replace(".ts\";", ".js\";"));
		}
	}
	// The native side, now, so the glue contract covers it with the TypeScript.
	let mut glue = match mode {
		Mode::Node(build) => {
			let rust = format!(
				"{}{}/// The glue contract, which `load` checks before any other call.\nfn {space}_contract() -> u64 {{\n\t0x{GLUE}\n}}\n\n",
				g.rust,
				rust2_c::abi::holder_fn(&g.holders)
			);
			build(NodeGlue {
				prefix: p,
				space: &space,
				rust: &rust,
				calls: &g.calls,
				externs: &g.externs,
				frees: &g.frees,
				kinds: &g.kind_frees,
				handles: &g.handle_frees,
			})
		}
		Mode::Web { glue, .. } => glue(&space, &g.rust),
	};
	seal(contract, &mut files, &mut glue, runtimes);
	// Each module's JavaScript and declarations, a share of the modules a thread.
	let threads = std::thread::available_parallelism().map_or(1, usize::from);
	let share = files.len().div_ceil(threads).max(1);
	let emits: Vec<Result<(String, String), String>> = std::thread::scope(|s| {
		let shares: Vec<_> = (files.chunks(share))
			.map(|share| {
				s.spawn(move || {
					share
						.iter()
						.map(|(name, ts)| javascript::emit(name, ts))
						.collect::<Vec<_>>()
				})
			})
			.collect();
		shares
			.into_iter()
			.flat_map(|handle| handle.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
			.collect()
	});
	let mut emitted = Vec::new();
	for ((name, _), emit) in files.iter().zip(emits) {
		let (js, mut dts) = emit?;
		// Declarations keep no import only a doc names, which the links need.
		if let Some(imports) = namespaces.get(name) {
			let at = dts.find('\n').map_or(0, |at| at + 1);
			dts.insert_str(at, imports);
		}
		let stem = name.strip_suffix(".ts").expect("each module is a .ts file");
		emitted.push((format!("{stem}.js"), js));
		emitted.push((format!("{stem}.d.ts"), dts));
	}
	files.extend(emitted);
	files.push(("package.json".to_string(), package_json(facade, p, node)));
	Ok(Output {
		names: g.locked,
		files,
		glue,
	})
}

/// One crate's entry point of a family's web binding, `packages/<crate>/index.ts` and its
/// JavaScript and declarations: each of `symbols`, a name and whether it is a type's, re-exported
/// from the binding's own modules, so every crate's handles are the one module's. Nothing for a
/// crate with nothing on the web.
pub fn entry<'a>(
	symbols: impl IntoIterator<Item = (&'a str, bool)>,
	web: &Output,
) -> Result<Vec<(&'static str, String)>, String> {
	let mut lines = BTreeSet::new();
	for (symbol, ty) in symbols {
		if !ty {
			lines.insert(format!("export {{ {symbol} }} from \"../../index.ts\";"));
		// The name table holds native-only types too, which have no module.
		} else if web.files.iter().any(|(path, _)| *path == format!("{symbol}.ts")) {
			lines.insert(format!("export * as {symbol} from \"../../{symbol}.ts\";"));
		}
	}
	if lines.is_empty() {
		return Ok(Vec::new());
	}
	let mut ts = String::from(
		"// Generated by rust2-ffi: one crate's items of the web binding. Do not edit.\n\nexport { load, unload } from \"../../index.ts\";\n",
	);
	for line in lines {
		let _ = writeln!(ts, "{line}");
	}
	let (js, dts) = javascript::emit("index.ts", &ts)?;
	Ok(vec![("index.ts", ts), ("index.js", js), ("index.d.ts", dts)])
}

/// The npm package the binding is, named and versioned as the facade: each module by its
/// name, the runtime as `<package>/rt`, and the module `cargo build` makes, which the
/// package holds beside them, with `@rust2/std` as a peer, which asks for the app's one copy
/// rather than nesting a second whose classes no other export's values match.
fn package_json(facade: &Package, lib: &str, node: bool) -> String {
	// By hand, since a condition's order is its precedence: `types` before `default`.
	let json = |s: &str| serde_json::Value::from(s).to_string();
	let module = |path: &str| format!("{{ \"types\": \"./{path}.d.ts\", \"default\": \"./{path}.js\" }}");
	// The `@rust2/std` this rust2 holds, or any later one of its ABI.
	let (std_name, std) = (json(STD_NAME), json(&format!("^{}", std_version("web"))));
	if node {
		return format!(
			"{{\n\t\"name\": {},\n\t\"version\": {},\n\t\"description\": {},\n\t\"type\": \"module\",\n\t\"sideEffects\": false,\n\t\"exports\": {{\n\t\t\".\": {},\n\t\t\"./{lib}.node\": \"./{lib}.node\",\n\t\t\"./*\": {}\n\t}},\n\t\"peerDependencies\": {{\n\t\t{std_name}: {std}\n\t}},\n\t\"files\": [\"*.js\", \"*.d.ts\", \"{lib}.node\"]\n}}\n",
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

/// The imports of the runtime and the glue that `code` names.
fn module_imports(code: &str) -> String {
	let mut out = String::new();
	// Each use of either is a member's, which a field or parameter of that name is not.
	if uses(code, "rt.") {
		out.push_str("import * as rt from \"./rt.ts\";\n");
	}
	if uses(code, "g.") {
		out.push_str("import * as g from \"./glue.ts\";\n");
	}
	if uses(code, "std.") {
		out.push_str(&std_import());
	}
	out
}

/// The import of `@rust2/std`, as `std`.
fn std_import() -> String {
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
fn uses(code: &str, name: &str) -> bool {
	let ident = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$';
	code.match_indices(name).any(|(at, _)| {
		let before = code[..at].chars().next_back();
		let after = code[at + name.len()..].chars().next();
		let whole = name.ends_with('.') || !after.is_some_and(ident);
		!before.is_some_and(|c| ident(c) || c == '.' || c == '"') && whole
	})
}

/// The type-only imports of `refs`, by the module each type is, but `module`'s own.
fn type_imports(refs: &BTreeSet<String>, module: &str) -> String {
	(refs.iter())
		.filter(|name| name.as_str() != module)
		.map(|name| format!("import type {{ {name} }} from \"./{name}.ts\";\n"))
		.collect()
}

/// Code ending in one newline.
fn trim(mut code: String) -> String {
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
struct Module {
	refs: BTreeSet<String>,
	body: String,
	/// Each export by its local name.
	renames: BTreeMap<String, String>,
	/// The names it exports.
	exports: BTreeSet<String>,
}

struct Gen<'a> {
	abi: &'a Abi<'a>,
	/// The API's targets the binding serves, one bit each.
	mask: u64,
	/// Whether it is Node's, which lowers into the memory its addon lends at the native C
	/// ABI's layouts, whose pointers and `usize` are 64 bits.
	node: bool,
	/// For Node: each C function the TypeScript calls through the addon, by name, as each
	/// value crosses.
	calls: BTreeMap<String, NodeSig>,
	/// For Node: each C function JavaScript implements, the addon calling it, by name.
	externs: BTreeMap<String, NodeSig>,
	/// For Node: each C function that frees the future it takes first, whose index the
	/// addon frees with it.
	frees: BTreeSet<String>,
	/// For Node: each object type's free, which a handle's kind names, and each future's, by
	/// its index plus one in the addon's table of them, which each handle's slot holds for
	/// the environment's teardown.
	kind_frees: Vec<String>,
	/// For Node: [`Self::kind_frees`]'s index plus one of each handle type's free, by the C
	/// type, which the addon's glue reads for each handle it makes.
	handle_frees: BTreeMap<String, usize>,
	/// For Node: whether the call [`Gen::invoke`] wrote last lowers or lifts any value
	/// through the scratch memory, so its body runs in a frame of the stack.
	framed: bool,
	/// For Node: whether the arguments lowering are a call's whose lowering may run
	/// JavaScript and gives before the addon converts them: each handle's index is read
	/// after the rest, refusing a closed one, and each 64-bit integer checked, so the addon's
	/// conversion cannot fail after a give.
	holding: bool,
	/// The TypeScript type of a [`Type::Payload`] where it is written: the function's type
	/// parameter `T`, or `unknown` in the glue's poll, which the function casts to it.
	payload: &'static str,
	/// The namespace of the glue's C names, apart from the export's.
	space: String,
	/// Each exported type's name, by its C name.
	classes: HashMap<String, String>,
	/// The module being written, whose types its code names are imported.
	module: String,
	modules: BTreeMap<String, Module>,
	/// The glue's readers, writers, trampolines, and tables, by name.
	helpers: BTreeMap<String, String>,
	/// Each reader's name, by the type it reads.
	readers: HashMap<Type, String>,
	/// Each writer's name, by the type it writes.
	writers: HashMap<Type, String>,
	/// What the module imports from `rust2`, by name: the JavaScript calling what implements it.
	imports: BTreeMap<String, String>,
	/// The Rust glue: the imports and tables of what JavaScript implements.
	rust: String,
	/// Each C signature of a closure, whose import is `fn_<n>`.
	relays: Vec<Ty>,
	/// Each closure type, whose trampoline is `t<n>`.
	trampolines: Vec<Type>,
	/// Each name `index.ts` exports, with what claimed it.
	names: BTreeMap<String, String>,
	locked: BTreeMap<String, String>,
	errors: Vec<String>,
	/// Each wrapper the glue defines, which passes a C function's floats through memory.
	wrapped: BTreeSet<String>,
	/// The TypeScript name a failed check's error names a call of each C function by, by
	/// its C name.
	hosts: HashMap<String, String>,
	/// What holds a borrow each function's call takes past it, as an error names it, by
	/// the function's C name, which `<prefix>_status_holder` gives.
	holders: BTreeMap<String, String>,
	/// Whether any emitted signature uses `std.StrRef` (or a `Ty::View` of `&str`).
	uses_str_ref: bool,
	/// Whether any emitted signature uses `std.ReadonlyBytes` (or a `Ty::View` of `&[u8]`).
	uses_bytes_ref: bool,
}

impl<'a> Gen<'a> {
	/// A C name without the prefix.
	fn bare<'n>(&self, c: &'n str) -> &'n str {
		&c[self.abi.prefix.len() + 1..]
	}

	/// `text`, a function's docs without its sections, then its `# Errors`, naming the
	/// error its `Err` holds, and its `# Panics` as when it aborts.
	fn function_docs(&mut self, function: &Function, text: String) -> String {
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
	fn link(&self, target: doc::Target<'_>) -> Option<(String, String, String)> {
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
	fn class(&self, c: &str) -> String {
		self.classes.get(c).cloned().unwrap_or_else(|| pascal(self.bare(c)))
	}

	/// Whether an item on `on` is on the binding's target.
	fn here(&self, on: rust2_ir::ir::On) -> bool {
		on.0 & self.mask != 0
	}

	/// The binding's check that the library's target has `what`, an item on `on`, where its one
	/// package serves a target that lacks it: it throws there before the call reaches Rust,
	/// whose glue would abort.
	fn lacks(&self, on: rust2_ir::ir::On, what: &str) -> Option<String> {
		(on.0 & self.mask != self.mask).then(|| format!("rt.on(0x{:x}n, \"{what}\");", on.0 & self.mask))
	}

	fn out(&mut self) -> &mut Module {
		self.modules.entry(self.module.clone()).or_default()
	}

	/// The type `name`, named in the module being written.
	fn named(&mut self, name: String) -> String {
		let module = self.module.clone();
		self.modules.entry(module).or_default().refs.insert(name.clone());
		name
	}

	// Types.

	/// The type accepted from JavaScript, including fields that cross both ways.
	fn tt(&mut self, ty: &Type) -> String {
		self.type_at(ty, Position::Shared)
	}

	fn type_at(&mut self, ty: &Type, position: Position) -> String {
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
	fn cb_param_t(&mut self, ty: &Type) -> String {
		if let Type::Ref(m, inner) = ty
			&& let Type::Object(i) = **inner
			&& self.abi.refable(i)
		{
			return self.ref_t(*m, &Lent::Object(i));
		}
		self.tt(ty)
	}

	/// `DeepReadonly` of a non-opaque record or data enum, else its ordinary TypeScript type.
	fn readonly_t(&mut self, ty: &Type) -> String {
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
	fn rust_tag(&self, ty: &Type) -> String {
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
	fn ref_tag(&self, lent: &Lent) -> String {
		match lent {
			Lent::Bytes => "bytes".to_string(),
			Lent::Str => "str".to_string(),
			Lent::Object(i) => self.abi.object(*i),
			Lent::Value(ty) => self.abi.value_stem(ty),
		}
	}

	/// The element type of a borrowed slice `&[item]` / `&mut [item]`, nominally branded by
	/// Rust type unless `item` is already a nominally branded object handle.
	fn slice_elem_t(&mut self, item: &Type, mut_ref: bool) -> String {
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
	fn value_ref_inner_t(&mut self, ty: &Type, mut_ref: bool) -> String {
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
	fn ref_t(&mut self, m: Mutability, lent: &Lent) -> String {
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
			(Mutability::Mut, Lent::Bytes | Lent::Str) => {
				unreachable!("Rust &mut [u8] and &mut str are not Lent::Bytes/Str")
			}
		}
	}

	/// The disposable TypeScript type returned by an owning value-node conversion (`asRef`/`asMut`/`intoRef`/`intoMut`).
	fn owned_ref_t(&mut self, m: Mutability, ty: &Type) -> String {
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
	fn view_param_t(&mut self, inner: &Type) -> String {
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
	fn back_t(&mut self, back: &Back) -> String {
		let t = self.ref_t(back.m, &back.lent);
		match back.optional {
			true => format!("{t} | undefined"),
			false => t,
		}
	}

	/// The runtime expression reading a returned borrow `back` at `p`, keeping `keep` strongly
	/// reachable so GC does not finalize the owner while the returned ref is live.
	fn back_get(&mut self, back: &Back, p: &str, keep: Option<&str>) -> String {
		let or = if back.optional { "Or" } else { "" };
		let tail = match keep {
			Some(k) => format!(", {k}"),
			None => String::new(),
		};
		match (back.m, &back.lent) {
			(Mutability::Not, Lent::Bytes) => {
				self.uses_bytes_ref = true;
				format!("rt.bytesRefGet{or}({p}{tail})")
			}
			(Mutability::Not, Lent::Str) => {
				self.uses_str_ref = true;
				format!("rt.strRefGet{or}({p}{tail})")
			}
			(Mutability::Not, Lent::Object(i)) => {
				let t = self.named(self.class(&self.abi.object(*i)));
				let tag = self.abi.object(*i);
				format!("rt.refGet{or}<{t}>({p}, \"{tag}\"{tail})")
			}
			(Mutability::Mut, Lent::Object(i)) => {
				let t = self.named(self.class(&self.abi.object(*i)));
				let tag = self.abi.object(*i);
				format!("rt.refMutGet{or}<{t}>({p}, \"{tag}\"{tail})")
			}
			(Mutability::Not, Lent::Value(ty @ Type::List(Collection::Slice, item))) => {
				let t = self.slice_elem_t(item, false);
				let tag = self.abi.value_stem(ty);
				format!("rt.sliceGet{or}<{t}>({p}, \"{tag}\"{tail})")
			}
			(Mutability::Mut, Lent::Value(ty @ Type::List(Collection::Slice, item))) => {
				let t = self.slice_elem_t(item, true);
				let tag = self.abi.value_stem(ty);
				format!("rt.sliceMutGet{or}<{t}>({p}, \"{tag}\"{tail})")
			}
			(Mutability::Not, Lent::Value(ty)) => {
				let t = self.value_ref_inner_t(ty, false);
				let tag = self.abi.value_stem(ty);
				format!("rt.refGet{or}<{t}>({p}, \"{tag}\"{tail})")
			}
			(Mutability::Mut, Lent::Value(ty)) => {
				let t = self.value_ref_inner_t(ty, true);
				let tag = self.abi.value_stem(ty);
				format!("rt.refMutGet{or}<{t}>({p}, \"{tag}\"{tail})")
			}
			(Mutability::Mut, Lent::Bytes | Lent::Str) => {
				unreachable!("Rust &mut [u8] and &mut str are not Lent::Bytes/Str")
			}
		}
	}

	/// Statements allocating and writing a `std_ref` parameter `e` into `local`, checking its
	/// runtime Rust ABI tag (and handle kind for `Lent::Object`).
	fn pass_ref(&mut self, m: Mutability, lent: &Lent, local: &str, e: &str) -> String {
		let l = self.layout(&Ty::BytesRef);
		let is_mut = if m == Mutability::Mut { "true" } else { "false" };
		let tag = self.ref_tag(lent);
		match lent {
			Lent::Object(i) => {
				let kind = self.kind(*i);
				format!(
					"const {local} = rt.alloc({}, {});\nrt.refPut({local}, {e}, {is_mut}, \"{tag}\", {kind});",
					l.size, l.align
				)
			}
			_ => format!(
				"const {local} = rt.alloc({}, {});\nrt.refPut({local}, {e}, {is_mut}, \"{tag}\");",
				l.size, l.align
			),
		}
	}

	/// Statements allocating and writing a tagged `Ty::View` parameter `e` into `local`.
	fn pass_view(&mut self, view_name: &str, inner: &Type, local: &str, e: &str) -> String {
		let (l, offset) = self.view_layout(view_name);
		match inner {
			Type::Slice => format!(
				"const {local} = rt.alloc({}, {});\nrt.viewPutBytes({local}, {offset}, {e});",
				l.size, l.align
			),
			Type::Str => format!(
				"const {local} = rt.alloc({}, {});\nrt.viewPutStr({local}, {offset}, {e});",
				l.size, l.align
			),
			_ => {
				let tag = self.abi.value_stem(inner);
				let cast = format!("{e} as {}", self.tt(inner));
				let put = self.put(inner, &cast, &format!("{local} + {offset}"), Write::Read);
				format!(
					"const {local} = rt.alloc({}, {});\nif (!rt.viewPutRef({local}, {offset}, {e}, \"{tag}\")) {{\n{}\n}}",
					l.size,
					l.align,
					indent(&put)
				)
			}
		}
	}

	/// The layout of a tagged `Ty::View` struct and the byte offset of its `value` union.
	fn view_layout(&self, name: &str) -> (Layout, u32) {
		let (view, loan) = self
			.abi
			.views
			.get(name)
			.unwrap_or_else(|| panic!("`{name}` is no view of the API"));
		let v = self.layout(view);
		let r = self.layout(loan);
		let union_align = v.align.max(r.align);
		let union_size = round(v.size.max(r.size), union_align);
		let value_offset = round(1, union_align);
		(
			Layout {
				size: round(value_offset + union_size, union_align),
				align: union_align,
			},
			value_offset,
		)
	}

	/// The TypeScript type of `ty` inside an `Option`: an `Option` there is a `std.Option`,
	/// as a nullable of a nullable would merge their `None`s.
	fn inner_t(&mut self, ty: &Type, position: Position) -> String {
		match ty.base() {
			Type::Option(inner) => format!("std.Option<{}>", self.type_at(inner, position)),
			_ => self.type_at(ty, position),
		}
	}

	/// The TypeScript type of a `Result`'s error `err`: `std.UnitError` for `()`.
	fn err_t(&mut self, err: &Type, position: Position) -> String {
		match err {
			Type::Unit => "std.UnitError".to_string(),
			err => self.type_at(err, position),
		}
	}

	/// The error `err` of a failed call, owned at `p`: a new `std.UnitError` for `()`, which
	/// C passes no value of.
	fn error_get(&mut self, err: &Type, p: &str) -> String {
		match err {
			Type::Unit => "new std.UnitError()".to_string(),
			err => self.get(err, p, true),
		}
	}

	/// The type of a value `tt` gave `ty` as `t`: `undefined` for `()`, which is `void` returned.
	fn value(&mut self, ty: &Type, t: &str) -> String {
		match ty {
			Type::Unit => "undefined".to_string(),
			_ => t.to_string(),
		}
	}

	// The C ABI on wasm32.

	/// The size and alignment of a C type on wasm32.
	fn layout(&self, ty: &Ty) -> Layout {
		let l = |size, align| Layout { size, align };
		// Node's targets are 64-bit: a pointer and a `usize` are 8 bytes.
		let word = if self.node { 8 } else { 4 };
		match ty {
			Ty::Int(Int::Usize | Int::Isize)
			| Ty::Slot(_)
			| Ty::Handle { .. }
			| Ty::Future(_)
			| Ty::Out(_)
			| Ty::In(_)
			| Ty::InOut(_)
			| Ty::Fn(..)
			| Ty::Data
			| Ty::Jni(_) => l(word, word),
			Ty::StaticStr
			| Ty::StaticBytes
			| Ty::Buf
			| Ty::Waker
			| Ty::ForeignFuture
			| Ty::PayloadFuture
			| Ty::ValueFuture(_)
			| Ty::Payload
			| Ty::ForeignReader => l(3 * word, word),
			// Three words, then its epoch's 64 bits, aligned to them on every target.
			Ty::View(name) => self.view_layout(name).0,
			Ty::Ref(_) | Ty::BytesRef | Ty::StrRef => l((3 * word).next_multiple_of(8) + 8, 8),
			Ty::Void => l(0, 1),
			Ty::Bool => l(1, 1),
			Ty::Int(Int::U8 | Int::I8) => l(1, 1),
			Ty::Int(Int::U16 | Int::I16) => l(2, 2),
			Ty::Int(Int::U64 | Int::I64) => l(8, 8),
			Ty::Int(_) | Ty::F32 | Ty::Char | Ty::Enum(_) | Ty::Poll | Ty::Status => l(4, 4),
			Ty::F64 => l(8, 8),
			Ty::U128 => l(16, 8),
			Ty::Duration => l(16, 8),
			Ty::IpAddr(Family::V4) => l(4, 1),
			Ty::IpAddr(Family::V6) => l(16, 1),
			Ty::IpAddr(Family::Any) => l(17, 1),
			Ty::SocketAddr(Family::V4) => l(6, 2),
			Ty::SocketAddr(Family::V6) => l(28, 4),
			Ty::SocketAddr(Family::Any) => l(32, 4),
			Ty::Struct(name) => self.struct_layout(name),
		}
	}

	/// The size and alignment of a struct of `fields`, and each field's offset.
	fn place(&self, fields: &[Ty]) -> (Layout, Vec<u32>) {
		let mut at = 0;
		let mut align = 1;
		let mut offsets = Vec::new();
		for field in fields {
			let l = self.layout(field);
			at = round(at, l.align);
			offsets.push(at);
			at += l.size;
			align = align.max(l.align);
		}
		(
			Layout {
				size: round(at, align),
				align,
			},
			offsets,
		)
	}

	/// What the C struct `name` is.
	fn shape(&self, name: &str) -> Shape {
		let abi = self.abi;
		if let Some(n) = abi.arrays.get(name) {
			return Shape::Bytes(*n as u32);
		}
		if let Some(ty) = abi.ranges.get(name) {
			return Shape::Fields(match ty {
				Type::Range(int) => vec![Ty::Int(*int), Ty::Int(*int)],
				Type::Bound(int) => vec![Ty::Enum(abi.rt("bound")), Ty::Int(*int)],
				Type::Bounds(int) => {
					let bound = Ty::Struct(abi.range(&Type::Bound(*int)));
					vec![bound.clone(), bound]
				}
				other => unreachable!("{other:?} is no range"),
			});
		}
		if let Some(elem) = abi.lists.get(name) {
			return Shape::Fields(vec![Ty::In(Box::new(abi.ty(elem))), Ty::Int(Int::Usize), Ty::Data]);
		}
		if let Some(inner) = abi.options.get(name) {
			return Shape::Fields(vec![Ty::Bool, abi.ty(inner)]);
		}
		if let Some(elements) = abi.tuples.get(name) {
			return Shape::Fields(elements.iter().map(|e| abi.ty(e)).collect());
		}
		if let Some((ok, err)) = abi.results.get(name) {
			return Shape::Fields(result_fields(abi, ok, err));
		}
		if let Some(i) = abi.record_named(name) {
			let record = &abi.api.records[i];
			if let Some(opaque) = &record.opaque {
				return Shape::Units(opaque.unit() as u32, opaque.units() as u32);
			}
			return Shape::Fields(record.fields.iter().map(|f| abi.ty(&f.ty)).collect());
		}
		if let Some(i) = abi.enum_named(name) {
			let payloads = (abi.api.enums[i].variants.iter())
				.filter(|v| !v.fields.is_empty())
				.map(|v| v.fields.iter().map(|f| abi.ty(&f.ty)).collect())
				.collect();
			return Shape::Union(payloads);
		}
		if (0..abi.api.callbacks.len()).any(|i| abi.callback(i) == name) {
			return Shape::Fields(vec![Ty::Data, Ty::Data]);
		}
		unreachable!("`{name}` is no struct of the API")
	}

	fn struct_layout(&self, name: &str) -> Layout {
		match self.shape(name) {
			Shape::Bytes(n) => Layout { size: n, align: 1 },
			Shape::Units(unit, units) => Layout {
				size: unit * units,
				align: unit,
			},
			Shape::Fields(fields) => self.place(&fields).0,
			Shape::Union(payloads) => {
				let (union, _) = self.union(&payloads);
				let align = union.align.max(4);
				Layout {
					size: round(round(4, union.align) + union.size, align),
					align,
				}
			}
		}
	}

	/// The layout of a union of `payloads`, each a struct of its fields, and where the union
	/// sits after an `int` tag.
	fn union(&self, payloads: &[Vec<Ty>]) -> (Layout, u32) {
		let mut size = 0;
		let mut align = 1;
		for payload in payloads {
			let (l, _) = self.place(payload);
			size = size.max(l.size);
			align = align.max(l.align);
		}
		let l = Layout {
			size: round(size, align),
			align,
		};
		(l, round(4, align))
	}

	/// The scalar a C type crosses a wasm call as, if it is one, or a struct of exactly one,
	/// to the binding: a float crosses through memory instead, as [`Self::floats`] says.
	fn scalar(&self, ty: &Ty) -> Option<Wasm> {
		self.wasm(ty).filter(|w| !matches!(w, Wasm::F32 | Wasm::F64))
	}

	/// Whether C's wasm32 ABI passes `ty` as a float, which the binding passes through memory
	/// instead, by a wrapper in the glue: a NaN's bits are lost in any float an engine
	/// converts to a number or back, as V8 quiets and, once it optimizes, canonicalizes one.
	fn floats(&self, ty: &Ty) -> bool {
		matches!(self.wasm(ty), Some(Wasm::F32 | Wasm::F64))
	}

	/// The scalar C's wasm32 ABI passes a C type as, if it is one, or a struct of exactly one.
	fn wasm(&self, ty: &Ty) -> Option<Wasm> {
		match ty {
			Ty::Void => None,
			// Node's `usize` is 64 bits, and a function's address, or a slot's, crosses whole.
			Ty::Int(Int::Usize | Int::Isize) | Ty::Fn(..) | Ty::Slot(_) if self.node => Some(Wasm::I64),
			Ty::Int(Int::U64 | Int::I64) => Some(Wasm::I64),
			Ty::F32 => Some(Wasm::F32),
			Ty::F64 => Some(Wasm::F64),
			Ty::Bool
			| Ty::Int(_)
			| Ty::Char
			| Ty::Enum(_)
			| Ty::Poll
			| Ty::Status
			| Ty::Handle { .. }
			| Ty::Future(_)
			| Ty::Out(_)
			| Ty::In(_)
			| Ty::InOut(_)
			| Ty::Fn(..)
			| Ty::Slot(_)
			| Ty::Data
			| Ty::Jni(_) => Some(Wasm::I32),
			Ty::StaticStr
			| Ty::StaticBytes
			| Ty::Buf
			| Ty::Waker
			| Ty::ForeignFuture
			| Ty::PayloadFuture
			| Ty::ValueFuture(_)
			| Ty::Payload
			| Ty::ForeignReader
			| Ty::View(_)
			| Ty::Ref(_)
			| Ty::BytesRef
			| Ty::StrRef
			| Ty::Duration
			| Ty::U128 => None,
			Ty::IpAddr(_) | Ty::SocketAddr(_) => None,
			Ty::Struct(name) => match self.shape(name) {
				Shape::Bytes(1) => Some(Wasm::I32),
				Shape::Units(unit, 1) => Some(if unit == 8 { Wasm::I64 } else { Wasm::I32 }),
				// Node's addon translates a pointer only where it crosses alone, so a struct of
				// one crosses through memory.
				Shape::Fields(fields) if fields.len() == 1 && self.node && Self::address(&fields[0]) => None,
				Shape::Fields(fields) if fields.len() == 1 => self.wasm(&fields[0]),
				_ => None,
			},
		}
	}

	/// Whether `ty` is an address, which Node's addon translates as it crosses.
	fn address(ty: &Ty) -> bool {
		matches!(
			ty,
			Ty::Handle { .. }
				| Ty::Future(_)
				| Ty::Out(_)
				| Ty::In(_)
				| Ty::InOut(_)
				| Ty::Fn(..)
				| Ty::Data
				| Ty::Jni(_)
		)
	}

	/// How a value of the C type `ty` crosses between Node's TypeScript and its addon.
	fn cross(&self, ty: &Ty) -> Cross {
		match ty {
			Ty::Void => Cross::Void,
			Ty::F32 | Ty::F64 => Cross::Float,
			Ty::Handle { .. } | Ty::Future(_) => Cross::Handle,
			Ty::Data => Cross::Token,
			// A slot's address, which JavaScript only passes back.
			Ty::Fn(..) | Ty::Slot(_) => Cross::Raw,
			Ty::Out(_) | Ty::In(_) | Ty::InOut(_) => Cross::Offset,
			Ty::Int(Int::U64 | Int::I64 | Int::Usize | Int::Isize) => Cross::Wide,
			Ty::Jni(_) => unreachable!("only Kotlin's glue passes a JNI value"),
			ty if Self::plain(ty) => Cross::Number,
			ty => match self.scalar(ty) {
				Some(Wasm::I32) => Cross::OneNumber,
				Some(Wasm::I64) => Cross::OneBig,
				_ => Cross::Copy,
			},
		}
	}

	/// For Node: record that the TypeScript calls the C function `name` of `params` and `ret`.
	fn called(&mut self, name: &str, params: &[Ty], ret: &Ty) {
		if !self.node || self.calls.contains_key(name) {
			return;
		}
		let names = (params.iter())
			.map(|ty| match ty {
				Ty::Handle { name, .. } => self.class(name),
				_ => String::new(),
			})
			.collect();
		let sig = NodeSig {
			params: params.iter().map(|ty| (ty.clone(), self.cross(ty))).collect(),
			ret: (ret.clone(), self.cross(ret)),
			names,
			direct: false,
			what: self.hosts.get(name).cloned().unwrap_or_else(|| name.to_string()),
		};
		self.calls.insert(name.to_string(), sig);
	}

	/// Whether a C type is a plain scalar, not a struct.
	fn plain(ty: &Ty) -> bool {
		!matches!(
			ty,
			Ty::F32
				| Ty::F64
				| Ty::StaticStr
				| Ty::StaticBytes
				| Ty::Buf
				| Ty::U128
				| Ty::Duration
				| Ty::SocketAddr(_)
				| Ty::IpAddr(_)
				| Ty::Struct(_)
				| Ty::Waker
				| Ty::ForeignFuture
				| Ty::PayloadFuture
				| Ty::ValueFuture(_)
				| Ty::Payload
				| Ty::ForeignReader
				| Ty::View(_)
				| Ty::Ref(_)
				| Ty::BytesRef
				| Ty::StrRef
		)
	}

	/// The `DataView` method suffix reading or writing the scalar `w` a struct of one holds.
	fn word(w: Wasm) -> (&'static str, &'static str) {
		match w {
			Wasm::I32 => ("Int32", ""),
			Wasm::I64 => ("BigInt64", ""),
			Wasm::F32 | Wasm::F64 => unreachable!("a float crosses through memory"),
		}
	}

	// Reading and writing values in memory.

	/// The value of type `ty` at the address `p`, its C value laid out as C's: Rust's to free
	/// where `own`, else lent.
	fn get(&mut self, ty: &Type, p: &str, own: bool) -> String {
		let abi = self.abi;
		let o = if own { "true" } else { "false" };
		if let Some(wide) = self.wide(ty) {
			return self.get(&wide, p, own);
		}
		match ty {
			Type::Unit => "undefined".to_string(),
			Type::Bool => format!("rt.dv().getUint8({p}) !== 0"),
			// Checked again as it is made, which costs a comparison, so no other path makes one.
			Type::NonZero(int) => format!("std.nonZero({})", self.get(&Type::Int(*int), p, own)),
			Type::NonZeroU128 => format!("std.nonZero(rt.u128Get({p}))"),
			Type::NonZeroI128 => format!("std.nonZero(rt.i128Get({p}))"),
			Type::Int(int) => match int {
				Int::U8 => format!("rt.dv().getUint8({p})"),
				Int::I8 => format!("rt.dv().getInt8({p})"),
				Int::U16 => format!("rt.dv().getUint16({p}, true)"),
				Int::I16 => format!("rt.dv().getInt16({p}, true)"),
				Int::U32 | Int::Usize => format!("rt.dv().getUint32({p}, true)"),
				Int::I32 | Int::Isize => format!("rt.dv().getInt32({p}, true)"),
				Int::U64 => format!("rt.u64Get({p})"),
				Int::I64 => format!("rt.i64Get({p})"),
			},
			Type::F32 => format!("rt.f32Get({p})"),
			Type::F64 => format!("rt.f64Get({p})"),
			Type::Char => format!("std.charCode(rt.dv().getUint32({p}, true))"),
			// The object of the token Rust handed over with it, as a future's output.
			Type::Js(_) => format!("rt.jsTake(rt.dv().getUint32({p}, true))"),
			Type::U128 => format!("rt.u128Get({p})"),
			Type::I128 => format!("rt.i128Get({p})"),
			Type::Str | Type::String => match own {
				true => format!("rt.str({p})"),
				false => format!("rt.strLent({p})"),
			},
			Type::Bytes => match own {
				true => format!("rt.returnedBytes({p})"),
				false => format!("std.bytesFromCopy(rt.bytesLent({p}))"),
			},
			Type::Slice | Type::Vec => match own {
				true => format!("rt.bytes_({p})"),
				false => format!("rt.bytesLent({p})"),
			},
			Type::Path | Type::PathBuf => match own {
				true => format!("{{ bytes: rt.bytes_({p}) }}"),
				false => format!("{{ bytes: rt.bytesLent({p}) }}"),
			},
			Type::Duration => format!("rt.durationGet({p})"),
			Type::Array(n) => format!("rt.mem().slice({p}, {p} + {n})"),
			Type::SocketAddr(Family::Any) => format!("rt.socketGet({p})"),
			Type::SocketAddr(Family::V4) => format!("rt.socketV4Get({p})"),
			Type::SocketAddr(Family::V6) => format!("rt.socketV6Get({p})"),
			Type::IpAddr(Family::Any) => format!("rt.ipGet({p})"),
			Type::IpAddr(Family::V4) => format!("rt.ipv4Get({p})"),
			Type::IpAddr(Family::V6) => format!("rt.ipv6Get({p})"),
			Type::Waker => format!("rt.wakerGet({p})"),
			Type::Object(i) => {
				let free = self.owned_free(*i, own);
				let at = self.handle_at(p, free);
				self.lift(ty, &at, own)
			}
			Type::Option(inner) if let Type::Object(i) = inner.base() => {
				let free = self.owned_free(*i, own);
				let at = self.handle_at(p, free);
				self.lift(ty, &at, own)
			}
			Type::Option(inner) if Abi::is_buf(inner) || matches!(inner.base(), Type::List(..)) => {
				let value = self.get(inner.base(), p, own);
				format!("(rt.isNone({p}) ? undefined : {value})")
			}
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.get(inner, p, own),
			Type::Enum(i) if abi.api.enums[*i].plain() => {
				let lift = self.enum_lift(*i);
				format!("{lift}(rt.dv().getInt32({p}, true))")
			}
			Type::Record(_)
			| Type::Enum(_)
			| Type::Option(_)
			| Type::Result(..)
			| Type::List(..)
			| Type::Tuple(_)
			| Type::Range(_)
			| Type::Bound(_)
			| Type::Bounds(_) => {
				let r = self.reader(ty);
				format!("{r}({p}, {o})")
			}
			// What the promise a payload future of this runtime settled to: its value, or a
			// throw of its rejection.
			Type::Payload => format!("rt.payloadGet({p})"),
			other => unreachable!("{other:?} is never read"),
		}
	}

	/// Only inline `Bytes` follow the caller's ownership. Lists always read their items.
	fn shares(&self, ty: &Type) -> bool {
		let api = self.abi.api;
		match ty.base() {
			Type::Bytes => true,
			Type::Option(inner) => self.shares(inner),
			Type::Result(ok, err) => self.shares(ok) || self.shares(err),
			Type::Tuple(items) => items.iter().any(|item| self.shares(item)),
			Type::Record(i) => api.records[*i].fields.iter().any(|f| self.shares(&f.ty)),
			Type::Enum(i) => api.enums[*i]
				.variants
				.iter()
				.flat_map(|v| &v.fields)
				.any(|f| self.shares(&f.ty)),
			_ => false,
		}
	}

	/// Statements writing the value `e` of type `ty` at the address `p`: bytes and text as a
	/// view of a copy on the stack, unless `Write::Return`, where Rust takes a buffer of its own. Each
	/// reads `e` once, as an argument of the runtime's writer, so a getter that grows memory
	/// runs before the view the value is written through is taken.
	fn put(&mut self, ty: &Type, e: &str, p: &str, write: Write) -> String {
		let abi = self.abi;
		if let Some(wide) = self.wide(ty) {
			return self.put(&wide, e, p, write);
		}
		let handle = match self.node {
			true => "rt.putHandle",
			false => "rt.put32",
		};
		match ty {
			Type::Unit => String::new(),
			Type::Bool => format!("rt.put8({p}, {e} ? 1 : 0);"),
			Type::F32 => format!("rt.f32Put({p}, {e});"),
			Type::F64 => format!("rt.f64Put({p}, {e});"),
			Type::Int(_) | Type::NonZero(_) | Type::Char => {
				let put = match ty {
					Type::Int(Int::U64) | Type::NonZero(Int::U64) => "u64Put",
					Type::Int(Int::I64) | Type::NonZero(Int::I64) => "i64Put",
					Type::Int(Int::U8 | Int::I8) | Type::NonZero(Int::U8 | Int::I8) => "put8",
					Type::Int(Int::U16 | Int::I16) | Type::NonZero(Int::U16 | Int::I16) => "put16",
					_ => "put32",
				};
				format!("rt.{put}({p}, {});", self.checked(ty, e))
			}
			Type::U128 => format!("rt.u128Put({p}, {e});"),
			Type::NonZeroU128 => format!("rt.u128Put({p}, std.nonZeroGet({e}));"),
			Type::I128 => format!("rt.i128Put({p}, {e});"),
			Type::NonZeroI128 => format!("rt.i128Put({p}, std.nonZeroGet({e}));"),
			Type::Str | Type::String => match write == Write::Return {
				true => format!("rt.copied({p}, {e});"),
				false => format!("rt.putStr({p}, {e});"),
			},
			Type::Slice | Type::Vec | Type::Bytes => match write == Write::Return {
				true => format!("rt.copiedBytes({p}, {e});"),
				false if *ty == Type::Bytes => format!("rt.putBytes({p}, {e}{});", write.share()),
				false => format!("rt.putBytes({p}, {e});"),
			},
			Type::Path | Type::PathBuf => format!("rt.putBytes({p}, {e}.bytes);"),
			Type::Duration => format!("rt.durationPut({p}, {e});"),
			Type::Array(n) => format!("rt.arrayPut({p}, {e}, {n});"),
			Type::SocketAddr(Family::Any) => format!("rt.socketPut({p}, {e});"),
			Type::SocketAddr(Family::V4) => format!("rt.socketV4Put({p}, {e});"),
			Type::SocketAddr(Family::V6) => format!("rt.socketV6Put({p}, {e});"),
			Type::IpAddr(Family::Any) => format!("rt.ipPut({p}, {e});"),
			Type::IpAddr(Family::V4) => format!("rt.ipv4Put({p}, {e});"),
			Type::IpAddr(Family::V6) => format!("rt.ipv6Put({p}, {e});"),
			Type::Object(_) if self.node => format!("{handle}({p}, {e});"),
			Type::Option(inner) if self.node && matches!(inner.base(), Type::Object(_)) => {
				format!("{handle}({p}, {e});")
			}
			Type::Object(_) => format!("{handle}({p}, rt.hold({e}));"),
			Type::Option(inner) if matches!(inner.base(), Type::Object(_)) => format!("{handle}({p}, rt.holdOr({e}));"),
			Type::Option(inner) if Abi::is_buf(inner) || matches!(inner.base(), Type::List(..)) => {
				let some = self.put(inner.base(), "some$", p, write);
				format!(
					"{{\n\tconst some$ = {e};\n\tif (some$ === undefined) rt.putNone({p});\n\telse {{\n{}\n\t}}\n}}",
					indent(&indent(&some))
				)
			}
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.put(inner, e, p, write),
			Type::Enum(i) if abi.api.enums[*i].plain() => {
				let lower = self.enum_lower(*i);
				format!("rt.put32({p}, {lower}({e}));")
			}
			Type::Callback(i, _) => {
				let vtable = self.vtable(*i);
				format!("rt.callbackPut({p}, {vtable}(), {e});")
			}
			Type::Waker => format!("rt.wakerOf({p}, {e});"),
			Type::Future => format!("rt.futureOf({p}, {e});"),
			Type::Reader => format!("rt.readerOf({p}, {e});"),
			Type::Record(_)
			| Type::Enum(_)
			| Type::Option(_)
			| Type::Result(..)
			| Type::List(..)
			| Type::Tuple(_)
			| Type::Range(_)
			| Type::Bound(_)
			| Type::Bounds(_) => {
				let w = self.writer(ty, write == Write::Return);
				let share = if self.shares(ty) { write.share() } else { "" };
				format!("{w}({p}, {e}{share});")
			}
			other => unreachable!("{other:?} is never written"),
		}
	}

	/// `e`, a value of the scalar type `ty`, as the number or limbs it crosses as, checked to
	/// be one of Rust's: a `std.Char` or `std.NonZero` checked as it was made, and an integer's
	/// width, which no type of TypeScript's holds, checked here.
	fn checked(&self, ty: &Type, e: &str) -> String {
		if let Some(wide) = self.wide(ty) {
			return self.checked(&wide, e);
		}
		match ty {
			Type::NonZero(int) => self.checked(&Type::Int(*int), &format!("std.nonZeroGet({e})")),
			Type::Int(int) => {
				let (min, max): (i64, i64) = match int {
					Int::U8 => (0, 0xff),
					Int::U16 => (0, 0xffff),
					Int::U32 | Int::Usize => (0, 0xffff_ffff),
					Int::I8 => (-0x80, 0x7f),
					Int::I16 => (-0x8000, 0x7fff),
					Int::I32 | Int::Isize => (-0x8000_0000, 0x7fff_ffff),
					Int::U64 | Int::I64 => return e.to_string(),
				};
				format!("std.int({e}, {min}, {max}, \"{}\")", int.rust())
			}
			Type::Char => format!("std.charOf({e})"),
			_ => e.to_string(),
		}
	}

	/// The wasm argument of the value `e` of type `ty`, whose C type is a plain scalar.
	fn lower(&mut self, ty: &Type, e: &str) -> String {
		if let Some(wide) = self.wide(ty) {
			return self.lower(&wide, e);
		}
		match ty {
			Type::Bool => format!("({e} ? 1 : 0)"),
			// Node's addon converts these itself.
			Type::Int(int @ (Int::U64 | Int::I64)) | Type::NonZero(int @ (Int::U64 | Int::I64)) if self.node => {
				match self.holding {
					true => format!("rt.{}Plain({})", int.rust(), self.checked(ty, e)),
					false => self.checked(ty, e),
				}
			}
			Type::Object(_) if self.node && self.holding => format!("rt.open({e})"),
			Type::Option(inner) if self.node && self.holding && matches!(inner.base(), Type::Object(_)) => {
				format!("rt.openOr({e})")
			}
			Type::Object(_) if self.node => format!("{e}.p"),
			Type::Option(inner) if self.node && matches!(inner.base(), Type::Object(_)) => format!("({e}?.p ?? 0)"),
			Type::Int(Int::U64) | Type::NonZero(Int::U64) => format!("std.u64Big({})", self.checked(ty, e)),
			Type::Int(Int::I64) | Type::NonZero(Int::I64) => format!("std.i64Big({})", self.checked(ty, e)),
			Type::Int(_) | Type::NonZero(_) | Type::Char => self.checked(ty, e),
			Type::Enum(i) => {
				let lower = self.enum_lower(*i);
				format!("{lower}({e})")
			}
			Type::Object(_) => format!("rt.hold({e})"),
			Type::Option(inner) if matches!(inner.base(), Type::Object(_)) => format!("rt.holdOr({e})"),
			// An `Arc` is its object's handle, lent as a `&T` is: Rust spends an owned one.
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.lower(inner, e),
			other => unreachable!("{other:?} is no scalar"),
		}
	}

	/// The value of type `ty` of what a wasm call returned, `e`, whose C type is a plain
	/// scalar: a handle owned where `own`, else lent.
	fn lift(&mut self, ty: &Type, e: &str, own: bool) -> String {
		if let Some(wide) = self.wide(ty) {
			return self.lift(&wide, e, own);
		}
		match ty {
			Type::Unit => "undefined".to_string(),
			// Node's addon returns each as its own value, which a checked type holds.
			Type::Bool | Type::Int(_) if self.node => e.to_string(),
			Type::NonZero(int) => format!("std.nonZero({})", self.lift(&Type::Int(*int), e, own)),
			Type::Char if self.node => format!("std.charCode({e})"),
			Type::Bool => format!("{e} !== 0"),
			Type::Int(int) => match int {
				Int::U8 => format!("{e} & 0xff"),
				Int::U16 => format!("{e} & 0xffff"),
				Int::U32 | Int::Usize => format!("{e} >>> 0"),
				Int::I8 => format!("({e} << 24) >> 24"),
				Int::I16 => format!("({e} << 16) >> 16"),
				Int::I32 | Int::Isize => format!("{e} | 0"),
				Int::U64 => format!("std.u64OfBig({e})"),
				Int::I64 => format!("std.i64OfBig({e})"),
			},
			Type::Char => format!("std.charCode({e} >>> 0)"),
			Type::Enum(i) => {
				let lift = self.enum_lift(*i);
				format!("{lift}({e})")
			}
			Type::Object(i) => {
				let kind = self.kind(*i);
				let t = self.tt(ty);
				match own {
					true => format!("new rt.Handle({e}, {kind}, true) as {t}"),
					false => format!("rt.lentHandle({e}, {kind}) as {t}"),
				}
			}
			Type::Option(inner) if matches!(inner.base(), Type::Object(_)) => {
				let some = self.lift(inner.base(), "h$", own);
				format!("((h$) => h$ === 0 ? undefined : {some})({e})")
			}
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.lift(inner, e, own),
			// The object of the token Rust handed over with it.
			Type::Js(_) => format!("rt.jsTake({e} >>> 0)"),
			other => unreachable!("{other:?} is no scalar"),
		}
	}

	/// What `ty` crosses as if a hash collection held as a `Map` or `Set`.
	fn native(&self, ty: &Type) -> Option<Native> {
		native(ty, self.node)
	}

	/// Node's `usize` or `isize` type `ty` as the 64-bit integer it is there.
	fn wide(&self, ty: &Type) -> Option<Type> {
		if !self.node {
			return None;
		}
		match ty {
			Type::Int(Int::Usize) => Some(Type::Int(Int::U64)),
			Type::Int(Int::Isize) => Some(Type::Int(Int::I64)),
			Type::NonZero(Int::Usize) => Some(Type::NonZero(Int::U64)),
			Type::NonZero(Int::Isize) => Some(Type::NonZero(Int::I64)),
			_ => None,
		}
	}

	/// The handle at `p`, as the wasm call that returned it would: Node's index for the
	/// address there, whose slot the environment's teardown frees with `free`, as
	/// [`Self::slot_free`] numbers it, or else the address itself.
	fn handle_at(&self, p: &str, free: usize) -> String {
		match self.node {
			true => format!("rt.handleAt({p}, {free})"),
			false => format!("rt.dv().getUint32({p}, true)"),
		}
	}

	/// For Node: the index plus one of `free`, the C function freeing a handle of the C type
	/// `handle`, in the addon's table of frees, added if new.
	fn slot_free(&mut self, handle: &str, free: String) -> usize {
		let i = match self.kind_frees.iter().position(|f| *f == free) {
			Some(i) => i + 1,
			None => {
				self.kind_frees.push(free);
				self.kind_frees.len()
			}
		};
		self.handle_frees.insert(handle.to_string(), i);
		i
	}

	/// For Node: [`Self::slot_free`] of object `i`'s free where its handle is owned, else 0,
	/// a lent one's, which frees nothing.
	fn owned_free(&mut self, i: usize, own: bool) -> usize {
		match self.node && own {
			true => {
				let c = self.abi.object(i);
				self.slot_free(&c, format!("{}_free", rust2_c::abi::stem(&c)))
			}
			false => 0,
		}
	}

	/// The kind of object `i`'s handles, defined once in the glue.
	fn kind(&mut self, i: usize) -> String {
		let abi = self.abi;
		let c = abi.object(i);
		let c_ = rust2_c::abi::stem(&c);
		let name = format!("k_{}", self.bare(&c));
		if !self.helpers.contains_key(&name) {
			let handle = Ty::Handle {
				name: c.clone(),
				constant: false,
			};
			// Node's addon frees a handle itself, by its free's index among its kinds'.
			let free = match self.node {
				true => self.slot_free(&c, format!("{c_}_free")).to_string(),
				false => {
					self.called(&format!("{c_}_free"), std::slice::from_ref(&handle), &Ty::Void);
					self.frees.insert(format!("{c_}_free"));
					format!("\"{c_}_free\"")
				}
			};
			let class = self.class(&c);
			if abi.checked[i] {
				let status = Ty::Out(Box::new(Ty::Status));
				self.hosts
					.insert(format!("{c_}_drop"), format!("{class}[Symbol.dispose]"));
				self.called(&format!("{c_}_drop"), &[handle, status], &Ty::Void);
			}
			let drop = match abi.checked[i] {
				true => format!(", drop: \"{c_}_drop\""),
				false => String::new(),
			};
			self.helpers.insert(
				name.clone(),
				format!("export const {name}: rt.Kind = {{ name: \"{class}\", free: {free}{drop} }};\n\n"),
			);
		}
		format!("g.{name}")
	}

	/// The glue's function lowering a plain enum `i`'s value to its discriminant.
	fn enum_lower(&mut self, i: usize) -> String {
		let abi = self.abi;
		let c = abi.enumeration(i);
		let name = format!("e_{}", self.bare(&c));
		if !self.helpers.contains_key(&name) {
			let module = std::mem::replace(&mut self.module, "glue".to_string());
			let t = self.tt(&Type::Enum(i));
			self.module = module;
			let e = &abi.api.enums[i];
			let cases: Vec<String> = (e.variants.iter())
				.filter(|v| self.here(v.on))
				.map(|v| {
					let lacks = (self.lacks(v.on, &format!("{}::{}", e.path.join("::"), v.name)))
						.map(|check| format!("\t\t\t{check}\n"))
						.unwrap_or_default();
					format!("\t\tcase \"{}\":\n{lacks}\t\t\treturn {};", v.name, v.discriminant)
				})
				.collect();
			self.helpers.insert(
				name.clone(),
				format!(
					"export function {name}(v: {t}): number {{\n\tswitch (v) {{\n{}\n\t\tdefault:\n\t\t\tthrow new RangeError(`${{String(v)}} is no {t}`);\n\t}}\n}}\n\n",
					cases.join("\n")
				),
			);
		}
		format!("g.{name}")
	}

	/// The glue's function lifting a plain enum `i`'s value from its discriminant.
	fn enum_lift(&mut self, i: usize) -> String {
		let abi = self.abi;
		let c = abi.enumeration(i);
		let name = format!("f_{}", self.bare(&c));
		if !self.helpers.contains_key(&name) {
			let module = std::mem::replace(&mut self.module, "glue".to_string());
			let t = self.tt(&Type::Enum(i));
			self.module = module;
			let e = &abi.api.enums[i];
			let cases: Vec<String> = (e.variants.iter())
				.filter(|v| self.here(v.on))
				.map(|v| format!("\t\tcase {}:\n\t\t\treturn \"{}\";", v.discriminant, v.name))
				.collect();
			self.helpers.insert(
				name.clone(),
				format!(
					"export function {name}(c: number): {t} {{\n\tswitch (c) {{\n{}\n\t\tdefault:\n\t\t\tthrow new RangeError(`{c}: an invalid value ${{c}}`);\n\t}}\n}}\n\n",
					cases.join("\n")
				),
			);
		}
		format!("g.{name}")
	}

	/// A helper's name for `ty`, `base` and a number apart from every other's.
	fn helper_name(&mut self, base: &str) -> String {
		abi::fresh_helper_name(&mut self.helpers, base)
	}

	/// The glue's function reading a value of type `ty`, a struct's, at a pointer.
	fn reader(&mut self, ty: &Type) -> String {
		if let Some(name) = self.readers.get(ty) {
			return format!("g.{name}");
		}
		let abi = self.abi;
		let c = match abi.ty(ty) {
			Ty::Struct(c) => c,
			other => unreachable!("{other:?} is no struct"),
		};
		let name = self.helper_name(&format!("r_{}", self.bare(&c)));
		self.readers.insert(ty.clone(), name.clone());
		let module = std::mem::replace(&mut self.module, "glue".to_string());
		let t = self.type_at(ty, Position::Output);
		let body = self.read_body(ty, &c).replace("void o;\n\t", "");
		let body = match uses(&body, "o") {
			true => body,
			false => format!("void o;\n\t{body}"),
		};
		self.module = module;
		self.helpers.insert(
			name.clone(),
			format!(
				"/** A `{}` at `p`. */\nexport function {name}(p: number, o: boolean): {t} {{\n\t{body}\n}}\n\n",
				abi.spell(ty)
			),
		);
		format!("g.{name}")
	}

	fn read_body(&mut self, ty: &Type, c: &str) -> String {
		let c_ = rust2_c::abi::stem(c);
		let abi = self.abi;
		let offsets = |g: &Self| match g.shape(c) {
			Shape::Fields(fields) => g.place(&fields).1,
			_ => Vec::new(),
		};
		match ty {
			Type::Record(i) if abi.api.records[*i].opaque.is_some() => {
				let size = self.layout(&Ty::Struct(c.to_string())).size;
				let t = self.tt(ty);
				format!("void o;\n\treturn rt.opaqueMade(rt.mem().slice(p, p + {size})) as {t};")
			}
			Type::Record(i) => {
				let record = &abi.api.records[*i];
				let at = offsets(self);
				let names = field_names(&record.fields);
				let fields: Vec<String> = (record.fields.iter().zip(at).zip(names))
					.map(|((f, at), name)| {
						let value = self.get_o(&f.ty, &format!("p + {at}"));
						format!("{name}: {value}")
					})
					.collect();
				format!("void o;\n\treturn {{ {} }};", fields.join(", "))
			}
			Type::Enum(i) => {
				let e = &abi.api.enums[*i];
				let Shape::Union(payloads) = self.shape(c) else {
					unreachable!("a data enum is a union")
				};
				let (_, u) = self.union(&payloads);
				let mut cases = Vec::new();
				for (n, variant) in e.variants.iter().enumerate() {
					// A variant the target lacks reads no fields, whose types it may lack too.
					if !self.here(variant.on) {
						continue;
					}
					let mut fields = vec![format!("tag: \"{}\"", variant.name)];
					if !variant.fields.is_empty() {
						let tys: Vec<Ty> = variant.fields.iter().map(|f| abi.ty(&f.ty)).collect();
						let (_, at) = self.place(&tys);
						for ((f, at), name) in variant.fields.iter().zip(at).zip(variant_fields(&variant.fields)) {
							let value = self.get_o(&f.ty, &format!("p + {}", u + at));
							fields.push(format!("{name}: {value}"));
						}
					}
					cases.push(format!("\t\tcase {n}:\n\t\t\treturn {{ {} }};", fields.join(", ")));
				}
				format!(
					"switch (rt.dv().getInt32(p, true)) {{\n{}\n\t\tdefault:\n\t\t\tthrow new RangeError(\"{c}: an invalid tag\");\n\t}}",
					cases.join("\n")
				)
			}
			Type::Option(inner) => {
				let at = offsets(self)[1];
				// An option inside is a `std.Option`. Where its `Some` holds a nullable or `()`,
				// the value its own reader gives tells its `None` apart; else it is read here, as
				// its reader would give an option it holds in another form.
				let value = match nested(inner) {
					Some(some) if Abi::nullable(some) || undefinable(some) => format!(
						"((s$) => s$ === {} ? std.None : {{ value: s$ }})({})",
						none_of(some),
						self.get_o(inner, &format!("p + {at}"))
					),
					Some(some) => {
						let held = match self.shape(&abi.option(some)) {
							Shape::Fields(fields) => self.place(&fields).1[1],
							_ => unreachable!("an option of a value is a struct"),
						};
						let value = self.get_o(some, &format!("p + {}", at + held));
						format!("(rt.dv().getUint8(p + {at}) !== 0 ? {{ value: {value} }} : std.None)")
					}
					None => self.get_o(inner, &format!("p + {at}")),
				};
				format!("return rt.dv().getUint8(p) !== 0 ? {value} : {};", none_of(inner))
			}
			Type::Result(ok, err) => {
				let at = offsets(self);
				let mut at = at[1..].iter();
				let mut side = |g: &mut Self, ty: &Type| match ty {
					Type::Unit => None,
					ty => Some(g.get_o(ty, &format!("p + {}", at.next().expect("a side's field")))),
				};
				let value = side(self, ok).unwrap_or_else(|| "undefined".to_string());
				let error = side(self, err).unwrap_or_else(|| "new std.UnitError()".to_string());
				format!("return rt.dv().getUint8(p) !== 0 ? std.Ok({value}) : std.Err({error});")
			}
			Type::List(..)
				if let Some(block) = ty.block()
					&& self.node =>
			{
				let array = typed_array(block);
				self.called(&format!("{c_}_free"), &[Ty::Struct(c.to_string())], &Ty::Void);
				format!(
					"const out = new {array}(rt.lenAt(p + 8));\n\trt.readInto(p, out);\n\tif (o) rt.w.{c_}_free(p);\n\treturn out;"
				)
			}
			Type::List(_, elem) if self.node => {
				let l = self.layout(&abi.ty(elem));
				let stride = round(l.size, l.align);
				let item = self.get_o(elem, &format!("ptr + i * {stride}"));
				let t = self.type_at(elem, Position::Output);
				let made = made(self.native(ty));
				self.called(&format!("{c_}_free"), &[Ty::Struct(c.to_string())], &Ty::Void);
				format!(
					"const len = rt.lenAt(p + 8);\n\tconst ptr = rt.mirror(p, len * {stride}, {});\n\tconst out: ({t})[] = [];\n\tfor (let i = 0; i < len; i++) out.push({item});\n\tif (o) {{\n\t\trt.u64Put(p + 8, 0);\n\t\trt.w.{c_}_free(p);\n\t}}\n\treturn {made};",
					l.align
				)
			}
			Type::List(..) if let Some(block) = ty.block() => {
				let array = typed_array(block);
				let size = self.layout(&abi.ty(block)).size;
				format!(
					"const d = rt.dv();\n\tconst ptr = d.getUint32(p, true);\n\tconst len = d.getUint32(p + 4, true);\n\tconst out = new {array}(rt.mem().buffer.slice(ptr, ptr + len * {size}));\n\tif (o) rt.w.{c_}_free(p);\n\treturn out;"
				)
			}
			Type::List(_, elem) => {
				let stride = {
					let l = self.layout(&abi.ty(elem));
					round(l.size, l.align)
				};
				let item = self.get_o(elem, &format!("ptr + i * {stride}"));
				let t = self.type_at(elem, Position::Output);
				let made = made(self.native(ty));
				format!(
					"const d = rt.dv();\n\tconst ptr = d.getUint32(p, true);\n\tconst len = d.getUint32(p + 4, true);\n\tconst out: ({t})[] = [];\n\tfor (let i = 0; i < len; i++) out.push({item});\n\tif (o) {{\n\t\trt.dv().setUint32(p + 4, 0, true);\n\t\trt.w.{c_}_free(p);\n\t}}\n\treturn {made};"
				)
			}
			Type::Tuple(elements) => {
				let at = offsets(self);
				let values: Vec<String> = (elements.iter().zip(at))
					.map(|(e, at)| self.get_o(e, &format!("p + {at}")))
					.collect();
				format!("return [{}];", values.join(", "))
			}
			Type::Range(int) => {
				let at = offsets(self);
				let int = Type::Int(*int);
				let start = self.get(&int, &format!("p + {}", at[0]), true);
				let end = self.get(&int, &format!("p + {}", at[1]), true);
				format!("void o;\n\treturn {{ start: {start}, end: {end} }};")
			}
			Type::Bound(int) => {
				let at = offsets(self);
				let value = self.get(&Type::Int(*int), &format!("p + {}", at[1]), true);
				format!(
					"void o;\n\tswitch (rt.dv().getInt32(p, true)) {{\n\t\tcase 0:\n\t\t\treturn {{ tag: \"Unbounded\" }};\n\t\tcase 1:\n\t\t\treturn {{ tag: \"Included\", _0: {value} }};\n\t\tcase 2:\n\t\t\treturn {{ tag: \"Excluded\", _0: {value} }};\n\t\tdefault:\n\t\t\tthrow new RangeError(\"{c}: an invalid kind\");\n\t}}"
				)
			}
			Type::Bounds(int) => {
				let at = offsets(self);
				let bound = Type::Bound(*int);
				let start = self.get_o(&bound, &format!("p + {}", at[0]));
				let end = self.get_o(&bound, &format!("p + {}", at[1]));
				format!("return {{ start: {start}, end: {end} }};")
			}
			other => unreachable!("{other:?} has no reader"),
		}
	}

	/// [`Self::get`] of a value a reader reads, owned as its `o` says.
	fn get_o(&mut self, ty: &Type, p: &str) -> String {
		let owned = self.get(ty, p, true);
		let lent = self.get(ty, p, false);
		match owned == lent {
			true => owned,
			false => format!("(o ? {owned} : {lent})"),
		}
	}

	/// The glue's function writing a value of type `ty`, a struct's, at a pointer: buffers
	/// Rust takes where `take`.
	fn writer(&mut self, ty: &Type, take: bool) -> String {
		let key = match take {
			true => Type::Tuple(vec![ty.clone(), Type::Unit]),
			false => ty.clone(),
		};
		if let Some(name) = self.writers.get(&key) {
			return format!("g.{name}");
		}
		let abi = self.abi;
		let c = match abi.ty(ty) {
			Ty::Struct(c) => c,
			other => unreachable!("{other:?} is no struct"),
		};
		let base = match take {
			true => format!("t_{}", self.bare(&c)),
			false => format!("w_{}", self.bare(&c)),
		};
		let name = self.helper_name(&base);
		self.writers.insert(key, name.clone());
		let module = std::mem::replace(&mut self.module, "glue".to_string());
		let t = self.tt(ty);
		let share = if !take && self.shares(ty) {
			", share?: boolean"
		} else {
			""
		};
		let body = self.write_body(ty, &c, if take { Write::Return } else { Write::Field });
		self.module = module;
		self.helpers.insert(
			name.clone(),
			format!(
				"/** Write the `{}` `v` at `p`. */\nexport function {name}(p: number, v: {t}{share}): void {{\n{}\n}}\n\n",
				abi.spell(ty),
				indent(&body)
			),
		);
		format!("g.{name}")
	}

	fn write_body(&mut self, ty: &Type, c: &str, write: Write) -> String {
		let abi = self.abi;
		let offsets = |g: &Self| match g.shape(c) {
			Shape::Fields(fields) => g.place(&fields).1,
			_ => Vec::new(),
		};
		// An array's length, checked once it is known, before any item is written.
		let check = match ty {
			Type::List(Collection::Array(len), _) => format!(
				"\nif (n !== {len}) throw new RangeError(`${{n}} items are no {}`);",
				abi.spell(ty)
			),
			_ => String::new(),
		};
		match ty {
			Type::Record(i) if abi.api.records[*i].opaque.is_some() => {
				let size = self.layout(&Ty::Struct(c.to_string())).size;
				format!("rt.opaquePut(v, {size}, p);")
			}
			Type::Record(i) => {
				let record = &abi.api.records[*i];
				let at = offsets(self);
				let names = field_names(&record.fields);
				let lines: Vec<String> = (record.fields.iter().zip(at).zip(names))
					.map(|((f, at), name)| self.put(&f.ty, &format!("v.{name}"), &format!("p + {at}"), write))
					.collect();
				lines.join("\n")
			}
			Type::Enum(i) => {
				let e = &abi.api.enums[*i];
				let Shape::Union(payloads) = self.shape(c) else {
					unreachable!("a data enum is a union")
				};
				let (_, u) = self.union(&payloads);
				let mut cases = Vec::new();
				for (n, variant) in e.variants.iter().enumerate() {
					if !self.here(variant.on) {
						continue;
					}
					let mut body: Vec<String> = (self
						.lacks(variant.on, &format!("{}::{}", e.path.join("::"), variant.name)))
					.into_iter()
					.collect();
					body.push(format!("rt.dv().setInt32(p, {n}, true);"));
					if !variant.fields.is_empty() {
						let tys: Vec<Ty> = variant.fields.iter().map(|f| abi.ty(&f.ty)).collect();
						let (_, at) = self.place(&tys);
						for ((f, at), name) in variant.fields.iter().zip(at).zip(variant_fields(&variant.fields)) {
							body.push(self.put(&f.ty, &format!("v.{name}"), &format!("p + {}", u + at), write));
						}
					}
					body.push("return;".to_string());
					cases.push(format!("case \"{}\":\n{}", variant.name, indent(&body.join("\n"))));
				}
				cases.push(format!(
					"default:\n\tthrow new RangeError(`${{String((v as {{ tag: unknown }}).tag)}} is no variant of {c}`);"
				));
				format!("switch (v.tag) {{\n{}\n}}", indent(&cases.join("\n")))
			}
			Type::Option(inner) => {
				let at = offsets(self)[1];
				let some = self.put(inner, "v", &format!("p + {at}"), write);
				let none = none_of(inner);
				let narrowed = match nested(inner) {
					// An option inside is a `std.Option`. Where its `Some` holds a nullable or
					// `()`, its own writer takes it as that value; else it is written here.
					Some(some) if Abi::nullable(some) || undefinable(some) => {
						let put = self.put(inner, "s", &format!("p + {at}"), write);
						format!("\nconst s = v === std.None ? {} : v.value;\n{put}", none_of(some))
					}
					Some(some) => {
						let held = match self.shape(&abi.option(some)) {
							Shape::Fields(fields) => self.place(&fields).1[1],
							_ => unreachable!("an option of a value is a struct"),
						};
						let put = indent(&self.put(some, "s", &format!("p + {}", at + held), write));
						format!(
							"\nif (v === std.None) rt.dv().setUint8(p + {at}, 0);\nelse {{\n\trt.dv().setUint8(p + {at}, 1);\n\tconst s = v.value;\n{put}\n}}"
						)
					}
					None if undefinable(inner) => {
						let t = self.tt(inner);
						format!(
							"\nconst s = v as {t};\n{}",
							some.replace("(v", "(s").replace(" v,", " s,").replace(", v)", ", s)")
						)
					}
					None => format!("\n{some}"),
				};
				let some = indent(&format!("rt.dv().setUint8(p, 1);{narrowed}"));
				// Zeroed first, as Rust reads the whole struct, whose `value` a `None` leaves
				// unwritten: reused stack memory there may be no valid `bool`.
				let size = self.layout(&Ty::Struct(c.to_string())).size;
				format!(
					"rt.mem().fill(0, p, p + {size});\nif (v === {none}) rt.dv().setUint8(p, 0);\nelse {{\n{some}\n}}"
				)
			}
			Type::Result(ok, err) => {
				let at = offsets(self);
				let mut at = at[1..].iter();
				let mut side = |g: &mut Self, ty: &Type, e: &str| match ty {
					Type::Unit => String::new(),
					ty => {
						let put = g.put(ty, e, &format!("p + {}", at.next().expect("a side's field")), write);
						format!("\n{}", indent(&put))
					}
				};
				let value = side(self, ok, "v.value");
				let error = side(self, err, "v.error");
				// Zeroed first, as Rust reads the whole struct, whose inactive side stays
				// unwritten: reused stack memory there may be no valid `bool`.
				let size = self.layout(&Ty::Struct(c.to_string())).size;
				format!(
					"rt.mem().fill(0, p, p + {size});\nif (v.ok === true) {{\n\trt.dv().setUint8(p, 1);{value}\n}} else if (v.ok === false) {{\n\trt.dv().setUint8(p, 0);{error}\n}} else {{\n\tthrow new TypeError(\"a Result is Ok or Err\");\n}}"
				)
			}
			Type::List(..) if write == Write::Return => {
				self.errors.push(format!(
					"`{}` returned from JavaScript to Rust has no web form yet, which rust2-ffi should give it",
					abi.spell(ty)
				));
				String::new()
			}
			// Read as the engine keeps it, so no getter changes the bytes or kind Rust reads.
			Type::List(..)
				if let Some(block) = ty.block()
					&& self.node =>
			{
				let array = typed_array(block);
				let size = self.layout(&abi.ty(block)).size;
				format!(
					"const src = rt.typedBytes(v, \"{array}\", {size});\nconst n = src.length / {size};{check}\nconst ptr = rt.alloc(Math.max(n * {size}, 1), {size});\nrt.mem().set(src, ptr);\nrt.putList(p, ptr, n);"
				)
			}
			Type::List(_, elem) if self.node => {
				let l = self.layout(&abi.ty(elem));
				let stride = round(l.size, l.align);
				let item = self.put(elem, "x", &format!("ptr + i * {stride}"), Write::Read);
				let item = format!("const x = a[i];\n{item}");
				let items = items(self.native(ty));
				format!(
					"const a = {items};\nconst n = a.length;{check}\nconst ptr = rt.alloc(Math.max(n * {stride}, 1), {});\nfor (let i = 0; i < n; i++) {{\n{}\n}}\nrt.putList(p, ptr, n);",
					l.align,
					indent(&item)
				)
			}
			Type::List(..) if let Some(block) = ty.block() => {
				let array = typed_array(block);
				let size = self.layout(&abi.ty(block)).size;
				format!(
					"const src = rt.typedBytes(v, \"{array}\", {size});\nconst n = src.length / {size};{check}\nconst ptr = rt.alloc(Math.max(n * {size}, 1), {size});\nrt.mem().set(src, ptr);\nconst d = rt.dv();\nd.setUint32(p, ptr, true);\nd.setUint32(p + 4, n, true);\nd.setUint32(p + 8, 0, true);"
				)
			}
			Type::List(_, elem) => {
				let l = self.layout(&abi.ty(elem));
				let stride = round(l.size, l.align);
				let item = self.put(elem, "x", &format!("ptr + i * {stride}"), Write::Read);
				let item = format!("const x = a[i];\n{item}");
				let items = items(self.native(ty));
				format!(
					"const a = {items};\nconst n = a.length;{check}\nconst ptr = rt.alloc(Math.max(n * {stride}, 1), {});\nfor (let i = 0; i < n; i++) {{\n{}\n}}\nconst d = rt.dv();\nd.setUint32(p, ptr, true);\nd.setUint32(p + 4, n, true);\nd.setUint32(p + 8, 0, true);",
					l.align,
					indent(&item)
				)
			}
			Type::Tuple(elements) => {
				let at = offsets(self);
				let lines: Vec<String> = (elements.iter().enumerate().zip(at))
					.map(|((n, e), at)| self.put(e, &format!("v[{n}]"), &format!("p + {at}"), write))
					.collect();
				lines.join("\n")
			}
			Type::Range(int) => {
				let at = offsets(self);
				let int = Type::Int(*int);
				let start = self.put(&int, "v.start", &format!("p + {}", at[0]), write);
				let end = self.put(&int, "v.end", &format!("p + {}", at[1]), write);
				format!("{start}\n{end}")
			}
			Type::Bound(int) => {
				let at = offsets(self);
				let value = self.put(&Type::Int(*int), "v._0", &format!("p + {}", at[1]), write);
				format!(
					"switch (v.tag) {{\n\tcase \"Unbounded\":\n\t\trt.dv().setInt32(p, 0, true);\n\t\treturn;\n\tcase \"Included\":\n\t\trt.dv().setInt32(p, 1, true);\n\t\t{value}\n\t\treturn;\n\tcase \"Excluded\":\n\t\trt.dv().setInt32(p, 2, true);\n\t\t{value}\n\t\treturn;\n\tdefault:\n\t\tthrow new RangeError(\"a Bound is Included, Excluded, or Unbounded\");\n}}"
				)
			}
			Type::Bounds(int) => {
				let at = offsets(self);
				let bound = Type::Bound(*int);
				let start = self.put(&bound, "v.start", &format!("p + {}", at[0]), write);
				let end = self.put(&bound, "v.end", &format!("p + {}", at[1]), write);
				format!("{start}\n{end}")
			}
			other => unreachable!("{other:?} has no writer"),
		}
	}
}

/// What a C struct of the API is.
enum Shape {
	/// `[u8; N]`'s bytes.
	Bytes(u32),
	/// An opaque value's units, of their size each.
	Units(u32, u32),
	/// A struct of these fields.
	Fields(Vec<Ty>),
	/// A data enum: an `int` tag, then a union of each variant's fields.
	Union(Vec<Vec<Ty>>),
}

/// The fields of a `Result` of `ok` and `err`'s C struct: whether it is `Ok`, then each side
/// but a `()`.
fn result_fields(abi: &Abi<'_>, ok: &Type, err: &Type) -> Vec<Ty> {
	let sides = [ok, err]
		.into_iter()
		.filter(|ty| **ty != Type::Unit)
		.map(|ty| abi.ty(ty));
	std::iter::once(Ty::Bool).chain(sides).collect()
}

/// Whether a direct return lends bytes. Inside values only `bytes::Bytes` lends.
fn lends(ty: &Type) -> bool {
	matches!(ty, Type::Slice | Type::Vec | Type::Bytes)
}

/// Whether a value of `ty` is `undefined`, `()`, so its `Option` keeps `None` apart as
/// `std.None`. An `Option` inside another is a `std.Option` instead, as [`nested`] says.
fn undefinable(ty: &Type) -> bool {
	matches!(ty.base(), Type::Unit)
}

/// The `None` of an `Option<ty>`: `std.None` where `ty` is `undefined`, else `undefined`.
fn none_of(ty: &Type) -> &'static str {
	match undefinable(ty) {
		true => "std.None",
		false => "undefined",
	}
}

/// Where `ty` is what an `Option` holds and an `Option<T>` itself, which crosses as a
/// `std.Option<T>`: its `T`.
fn nested(ty: &Type) -> Option<&Type> {
	match ty.base() {
		Type::Option(inner) => Some(inner),
		_ => None,
	}
}

/// What `ty` crosses as if a hash collection held as a `Map` or `Set`, whose `SameValueZero`
/// is Rust's `Eq` for its key: a `boolean` or a number. A key held as an object keeps the
/// list, as `SameValueZero` compares an object by identity: a `std.Str`, a `std.Char`, and a
/// 64-bit integer's limbs past 2^53, a pointer-sized one's too where `p64` holds it as one.
fn native(ty: &Type, p64: bool) -> Option<Native> {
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
enum Native {
	Map,
	Set,
}

impl Native {
	/// The JavaScript class.
	fn class(self) -> &'static str {
		match self {
			Native::Map => "Map",
			Native::Set => "Set",
		}
	}
}

/// The value a reader returns of `out`, the array of a list's items: a `Map` or `Set` of
/// them for a hash collection [`native`] holds as one.
fn made(native: Option<Native>) -> String {
	match native {
		Some(native) => format!("new {}(out)", native.class()),
		None => "out".to_string(),
	}
}

/// A writer's array of the items of its list `v`, which throws a `TypeError` unless `v` is
/// an array, or the `Map` or `Set` a hash collection [`native`] holds as one.
fn items(native: Option<Native>) -> String {
	match native {
		Some(native) => format!("rt.items{}(v)", native.class()),
		None => "rt.items(v)".to_string(),
	}
}

/// The typed array holding a block's elements exactly.
fn typed_array(elem: &Type) -> &'static str {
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
fn field_names(fields: &[rust2_ir::ir::Field]) -> Vec<String> {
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
fn variant_fields(fields: &[rust2_ir::ir::Field]) -> Vec<String> {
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
fn param_name(name: &str) -> String {
	let name = camel(name);
	match RESERVED.contains(&name.as_str()) {
		true => format!("{name}_"),
		false => name,
	}
}

/// JSDoc holding `docs`, each line indented by `indent`, or nothing for none, then
/// `@deprecated` with its note where `deprecated` has one.
fn docs(docs: &str, deprecated: Option<&str>, indent: &str) -> String {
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

/// What a call into the module returned: nothing, a scalar, or a value at a pointer.
enum Ret {
	None,
	Value(String),
	At(String),
}

impl Gen<'_> {
	/// Statements making `local` the wasm argument, of the C type `c`, of `e` of type `ty`:
	/// a struct is copied onto the stack, and passed there, or as its one scalar.
	fn pass(&mut self, ty: &Type, c: &Ty, e: &str, local: &str) -> String {
		self.pass_with(ty, c, e, local, Write::Argument)
	}

	fn pass_with(&mut self, ty: &Type, c: &Ty, e: &str, local: &str, write: Write) -> String {
		if Self::plain(c) {
			return format!("const {local} = {};", self.lower(ty, e));
		}
		let l = self.layout(c);
		match self.scalar(c) {
			Some(w) => {
				let p = format!("{local}p");
				let put = self.put(ty, e, &p, write);
				format!(
					"const {p} = rt.alloc({}, {});\n{put}\nconst {local} = rt.dv().get{}({p}, true);",
					l.size.max(8),
					l.align.max(4),
					Self::word(w).0
				)
			}
			None => {
				let put = self.put(ty, e, local, write);
				format!("const {local} = rt.alloc({}, {});\n{put}", l.size.max(1), l.align)
			}
		}
	}

	/// Statements calling `sig`'s C function with `args`, into `lines`: a struct it returns is
	/// written through a pointer passed first, and with a status, a check it fails throws once
	/// it returns. Node's addon throws that itself, and counts the call's handles' holds.
	fn invoke(&mut self, sig: &Sig, args: Vec<String>, lines: &mut Vec<String>) -> Ret {
		self.invoke_at(sig, args, lines, "rp$")
	}

	/// [`Self::invoke`], naming the place a struct it returns is written `at`.
	fn invoke_at(&mut self, sig: &Sig, mut args: Vec<String>, lines: &mut Vec<String>, at: &str) -> Ret {
		let (name, ret, status) = (&sig.name, &sig.ret, sig.status().is_some());
		if status && !self.node {
			lines.push("const s$ = rt.alloc(4, 4);\nrt.dv().setInt32(s$, 0, true);".to_string());
			args.push("s$".to_string());
		}
		let params: Vec<Ty> = sig.params.iter().map(|(_, ty)| ty.clone()).collect();
		// Node's call of numbers and handles alone takes nothing of the stack.
		self.framed = self.framed(sig);
		// A wasm call's trap leaves `s.d` raised; a native call cannot trap.
		let (count, uncount) = match self.node {
			true => ("", ""),
			false => ("rt.s.d++;\n", "\nrt.s.d--;"),
		};
		let callee = self.callee(name, &params, ret);
		let sret = !Self::plain(ret) && self.scalar(ret).is_none();
		if sret {
			let l = self.layout(ret);
			lines.push(format!("const {at} = rt.alloc({}, {});", l.size, l.align));
			args.insert(0, at.to_string());
		}
		let call = format!("rt.w.{callee}({})", args.join(", "));
		let ret = match ret {
			Ty::Void => {
				lines.push(format!("{count}{call};{uncount}"));
				Ret::None
			}
			_ if sret => {
				lines.push(format!("{count}{call};{uncount}"));
				Ret::At(at.to_string())
			}
			ret if Self::plain(ret) => {
				lines.push(format!("{count}const r$ = {call};{uncount}"));
				Ret::Value("r$".to_string())
			}
			ret => {
				// A struct of one scalar comes back as it, which is read as the struct once
				// written back.
				let l = self.layout(ret);
				let w = self.scalar(ret).expect("a struct of one scalar");
				lines.push(format!(
					"{count}const r$ = {call};{uncount}\nconst {at} = rt.alloc({}, {});\nrt.dv().set{}({at}, r$, true);",
					l.size.max(8),
					l.align.max(4),
					Self::word(w).0
				));
				Ret::At(at.to_string())
			}
		};
		if status && !self.node {
			let what = self.hosts.get(name).map_or(name.as_str(), String::as_str);
			lines.push(format!("rt.status(s$, \"{what}\");"));
		}
		ret
	}

	/// Whether a call of `sig` runs in a frame of the stack: any but Node's call of numbers
	/// and handles alone.
	fn framed(&self, sig: &Sig) -> bool {
		!self.node || self.lowers(sig) || !(sig.ret == Ty::Void || Self::scalar_cross(self.cross(&sig.ret)))
	}

	/// Whether a call of `sig` takes anything but numbers and handles, whose lowering may run
	/// JavaScript or give Rust a value.
	fn lowers(&self, sig: &Sig) -> bool {
		!(sig.params.iter())
			.filter(|(_, ty)| !abi::is_status(ty))
			.all(|(_, ty)| Self::scalar_cross(self.cross(ty)))
	}

	/// Whether a value crossing as `c` crosses as itself, a number or a handle's index.
	fn scalar_cross(c: Cross) -> bool {
		matches!(c, Cross::Number | Cross::Wide | Cross::Handle)
	}

	/// The value of type `ty` a call returned as `ret`, which the caller owns.
	fn result(&mut self, ty: &Type, ret: &Ret) -> String {
		match ret {
			Ret::None => "undefined".to_string(),
			Ret::Value(e) => self.lift(ty, e, true),
			Ret::At(p) => self.returned(ty, p),
		}
	}

	/// The value of type `ty` in the wasm parameter `e` of C type `c` of a call into
	/// JavaScript, which Rust lends if bytes or text, and else gives.
	fn incoming(&mut self, ty: &Type, c: &Ty, e: &str, lines: &mut Vec<String>) -> String {
		if Self::plain(c) {
			return self.lift(ty, e, true);
		}
		match self.scalar(c) {
			Some(w) => {
				let l = self.layout(c);
				let p = format!("{e}p");
				lines.push(format!(
					"const {p} = rt.alloc({}, {});\nrt.dv().set{}({p}, {e}, true);",
					l.size.max(8),
					l.align.max(4),
					Self::word(w).0
				));
				self.get_lent(ty, &p)
			}
			None => self.get_lent(ty, e),
		}
	}

	/// [`Self::get`] of what Rust passes a call into JavaScript: bytes and text lent, which
	/// it copies, and any other value given.
	fn get_lent(&mut self, ty: &Type, p: &str) -> String {
		// The glue's view lends a buffer through every option, but gives other
		// aggregates (including records with buffers) to the callback.
		let mut leaf = ty;
		while let Type::Option(inner) | Type::Ref(_, inner) = leaf {
			leaf = inner;
		}
		self.get(ty, p, !Abi::is_buf(leaf))
	}

	/// Statements returning `e` of type `ty` from a call into JavaScript, as the C type `c`,
	/// which Rust then owns: through `sret` if a struct it returns that way.
	fn outgoing(&mut self, ty: &Type, c: &Ty, e: &str, lines: &mut Vec<String>) {
		if matches!(ty.base(), Type::Object(_)) {
			self.errors.push(format!(
				"`{}` returned from JavaScript to Rust has no web form yet, which rust2-ffi should give it",
				self.abi.spell(ty)
			));
			return;
		}
		match c {
			Ty::Void => lines.push(format!("{e};")),
			c if Self::plain(c) => lines.push(format!("return {};", self.lower(ty, e))),
			c => {
				// The implementation runs once, though a writer may read what it returns twice.
				lines.push(format!("const v$ = {e};"));
				match self.scalar(c) {
					Some(w) => {
						let l = self.layout(c);
						let put = self.put(ty, "v$", "o$", Write::Return);
						lines.push(format!(
							"const o$ = rt.alloc({}, {});\n{put}\nreturn rt.dv().get{}(o$, true);",
							l.size.max(8),
							l.align.max(4),
							Self::word(w).0
						));
					}
					None => lines.push(self.put(ty, "v$", "r$", Write::Return)),
				}
			}
		}
	}

	/// The wasm parameters of a C function JavaScript implements taking `params` after its
	/// data and returning `ret`: `r$` first for a struct it returns through a pointer, then
	/// `data`, then `p0` and on.
	fn imported(&self, params: &[Ty], ret: &Ty) -> Vec<String> {
		let mut names = Vec::new();
		if !Self::plain(ret) && self.scalar(ret).is_none() {
			names.push("r$".to_string());
		}
		names.push("data".to_string());
		names.extend((0..params.len()).map(|n| format!("p{n}")));
		names
	}

	/// The wasm type of what a C function JavaScript implements returns, as TypeScript.
	fn wasm_ret(&self, ret: &Ty) -> &'static str {
		match ret {
			Ty::Void => "void",
			ret if self.node && self.cross(ret) == Cross::Wide => Self::wide_t(ret),
			ret => match self.scalar(ret) {
				Some(Wasm::I64) => "bigint",
				Some(_) => "number",
				None => "void",
			},
		}
	}

	/// The wasm type of a parameter of a C function JavaScript implements, as TypeScript.
	fn wasm_param(&self, ty: &Ty) -> &'static str {
		match self.scalar(ty) {
			_ if self.node && *ty == Ty::Bool => "boolean",
			_ if self.node && self.cross(ty) == Cross::Wide => Self::wide_t(ty),
			Some(Wasm::I64) => "bigint",
			_ => "number",
		}
	}

	/// The TypeScript type of Node's 64-bit integer `ty`, as its addon passes it.
	fn wide_t(ty: &Ty) -> &'static str {
		match ty {
			Ty::Int(Int::I64 | Int::Isize) => "std.i64",
			_ => "std.u64",
		}
	}

	/// The Rust glue's declaration of `name`, a C function the module imports from `rust2`
	/// taking `params` after its data and returning `ret`, and the function Rust calls it by:
	/// the import, or for a signature with a float, a shim passing each through memory, as
	/// the import takes it.
	fn import_decl(&mut self, name: &str, params: &[Ty], ret: &Ty) -> String {
		if self.node {
			// The addon defines it, calling the JavaScript `load` gives it by its name.
			let sig = NodeSig {
				params: params.iter().map(|ty| (ty.clone(), self.cross(ty))).collect(),
				ret: (ret.clone(), self.cross(ret)),
				names: vec![String::new(); params.len()],
				direct: false,
				what: String::new(),
			};
			self.externs.insert(name.to_string(), sig);
			return name.to_string();
		}
		let floats = self.floats(ret);
		let mut decls = Vec::new();
		let mut args = Vec::new();
		if floats {
			decls.push(format!("r: *mut {}", rs(ret)));
			args.push("r.as_mut_ptr()".to_string());
		}
		decls.push("data: *mut c_void".to_string());
		args.push("data".to_string());
		for (n, ty) in params.iter().enumerate() {
			match self.floats(ty) {
				true => {
					decls.push(format!("p{n}: *const {}", rs(ty)));
					args.push(format!("&raw const p{n}"));
				}
				false => {
					decls.push(format!("p{n}: {}", rs(ty)));
					args.push(format!("p{n}"));
				}
			}
		}
		let shimmed = floats || params.iter().any(|ty| self.floats(ty));
		let returns = match floats {
			true => "()".to_string(),
			false => rs(ret),
		};
		let _ = write!(
			self.rust,
			"#[link(wasm_import_module = \"rust2\")]\nunsafe extern \"C\" {{\n\tfn {name}({}) -> {returns};\n}}\n\n",
			decls.join(", ")
		);
		if !shimmed {
			return name.to_string();
		}
		// In a prefix of its own, which no import's name takes.
		let shim = format!("{}_shim_{}", self.space, &name[self.space.len() + 1..]);
		let params: String = (params.iter().enumerate())
			.map(|(n, ty)| format!(", p{n}: {}", rs(ty)))
			.collect();
		let call = format!("unsafe {{ {name}({}) }}", args.join(", "));
		let body = match floats {
			true => format!(
				"let mut r = std::mem::MaybeUninit::<{}>::uninit();\n\t{call};\n\tunsafe {{ r.assume_init() }}",
				rs(ret)
			),
			false => call,
		};
		let _ = write!(
			self.rust,
			"unsafe extern \"C\" fn {shim}(data: *mut c_void{params}) -> {} {{\n\t{body}\n}}\n\n",
			rs(ret)
		);
		shim
	}

	/// The C function JavaScript calls for `name`, which takes `params` and returns `ret`:
	/// itself, or for a signature with a float, a wrapper in the glue taking each through
	/// memory, as an out pointer passed first for its return.
	fn callee(&mut self, name: &str, params: &[Ty], ret: &Ty) -> String {
		let floats = self.floats(ret);
		if !floats && !params.iter().any(|ty| self.floats(ty)) {
			self.called(name, params, ret);
			return name.to_string();
		}
		let wrapper = format!("{}_x_{}", self.space, self.bare(name));
		if !self.wrapped.insert(wrapper.clone()) {
			return wrapper;
		}
		if let Some(host) = self.hosts.get(name).cloned() {
			self.hosts.insert(wrapper.clone(), host);
		}
		// The wrapper's own signature, each float through a pointer.
		let mut through: Vec<Ty> = Vec::new();
		if floats {
			through.push(Ty::Out(Box::new(ret.clone())));
		}
		for ty in params {
			through.push(match self.floats(ty) {
				true => Ty::In(Box::new(ty.clone())),
				false => ty.clone(),
			});
		}
		let through_ret = if floats { Ty::Void } else { ret.clone() };
		self.called(&wrapper, &through, &through_ret);
		let mut decls = Vec::new();
		if floats {
			decls.push(format!("r: *mut {}", rs(ret)));
		}
		let mut args = Vec::new();
		for (n, ty) in params.iter().enumerate() {
			match self.floats(ty) {
				true => {
					decls.push(format!("p{n}: *const {}", rs(ty)));
					args.push(format!("p{n}.read()"));
				}
				false => {
					decls.push(format!("p{n}: {}", rs(ty)));
					args.push(format!("p{n}"));
				}
			}
		}
		let call = format!("{name}({})", args.join(", "));
		let (body, returns) = match floats {
			true => (format!("r.write({call})"), "()".to_string()),
			false => (call, rs(ret)),
		};
		let _ = write!(
			self.rust,
			"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {wrapper}({}) -> {returns} {{\n\tunsafe {{ {body} }}\n}}\n\n",
			decls.join(", ")
		);
		wrapper
	}

	/// The glue's function giving the table index of the C function the Rust glue's `export`
	/// returns, read once.
	fn index_fn(&mut self, local: &str, export: &str, ret: Ty) -> String {
		if !self.helpers.contains_key(local) {
			self.called(export, &[], &ret);
			// A static's address, which Node's addon reads at once, serving no JavaScript, as
			// a call that gives a value may read it after its handles.
			if let Some(sig) = self.calls.get_mut(export) {
				sig.direct = true;
			}
			// Node's is the function's address, a `bigint`.
			let (t, zero) = match self.node {
				true => ("bigint", "0n"),
				false => ("number", "0"),
			};
			self.helpers.insert(
				local.to_string(),
				format!(
					"let {local}$: {t} = {zero};\nexport function {local}(): {t} {{\n\tif ({local}$ === {zero}) {local}$ = rt.w.{export}();\n\treturn {local}$;\n}}\n\n"
				),
			);
		}
		format!("g.{local}")
	}

	/// The glue's function giving the table of the trait `i`, whose methods JavaScript
	/// implements, made once with the module's imports.
	fn vtable(&mut self, i: usize) -> String {
		let abi = self.abi;
		let c = abi.callback(i);
		let c_ = rust2_c::abi::stem(&c);
		let bare = self.bare(&c).to_string();
		let local = format!("vt_{bare}");
		if self.helpers.contains_key(&local) {
			return format!("g.{local}");
		}
		let holding = std::mem::replace(&mut self.holding, false);
		let space = self.space.clone();
		let callback = &abi.api.callbacks[i];
		let rust = callback.path.join("::");
		let class = self.class(&c);
		let mut fields = vec!["free: Some(runtime::FREE)".to_string()];
		let members = method_names(&callback.methods);
		for (method, member) in callback.methods.iter().zip(&members) {
			let m = method.name();
			let name = format!("{space}_cb_{bare}_{m}");
			let params: Vec<Ty> = method.params.iter().map(|p| abi.ty(&p.ty)).collect();
			let ret = abi.ty(&method.ok);
			let called = self.import_decl(&name, &params, &ret);
			fields.push(format!("{}: Some({called})", abi::member(method)));
			// The import, which calls the implementation the token names.
			let module = std::mem::replace(&mut self.module, "glue".to_string());
			let t = self.named(class.clone());
			let wasm = self.imported(&params, &ret);
			let mut lines = Vec::new();
			let mut lent = Vec::new();
			let mut args = Vec::new();
			for (n, (param, c)) in method.params.iter().zip(&params).enumerate() {
				args.push(self.arg_in(&param.ty, c, &format!("p{n}"), &mut lines, &mut lent));
			}
			let call = format!("rt.find<{t}>(data).{member}({})", args.join(", "));
			let mut body = Vec::new();
			self.outgoing(&method.ok, &ret, &call, &mut body);
			self.module = module;
			let typed: Vec<String> = (wasm.iter())
				.map(|p| match p.strip_prefix('p').and_then(|n| n.parse::<usize>().ok()) {
					Some(n) => format!("{p}: {}", self.wasm_param(&params[n])),
					None => format!("{p}: number"),
				})
				.collect();
			let code = closed(&lines, &body, &lent);
			self.imports.insert(
				name,
				format!(
					"({}): {} =>\n\t\trt.out(\"{rust}::{m}\", () => {{\n{}\n\t\t}})",
					typed.join(", "),
					self.wasm_ret(&ret),
					indent(&indent(&indent(&code)))
				),
			);
		}
		let _ = write!(
			self.rust,
			"static {}: crate::{c_}_vtable = crate::{c_}_vtable {{\n\t{},\n}};\n\n#[unsafe(no_mangle)]\npub extern \"C\" fn {space}_vtable_{bare}() -> *const crate::{c_}_vtable {{\n\t&{}\n}}\n\n",
			format!("VTABLE_{bare}").to_uppercase(),
			fields.join(",\n\t"),
			format!("VTABLE_{bare}").to_uppercase(),
		);
		let export = format!("{space}_vtable_{bare}");
		let result = self.index_fn(&local, &export, Ty::Fn(Vec::new(), Box::new(Ty::Void)));
		self.holding = holding;
		result
	}

	/// The value a call into JavaScript passes its implementation for the parameter `e` of
	/// type `ty` and C type `c`: an object Rust lends for the call is closed after it.
	fn arg_in(&mut self, ty: &Type, c: &Ty, e: &str, lines: &mut Vec<String>, lent: &mut Vec<String>) -> String {
		if let Type::Ref(_, inner) = ty
			&& let Type::Object(i) = **inner
		{
			let kind = self.kind(i);
			let t = self.tt(inner);
			let l = format!("l{}", lent.len());
			lines.push(format!("const {l} = rt.lentHandle({e}, {kind}) as {t};"));
			lent.push(l.clone());
			return l;
		}
		self.incoming(ty, c, e, lines)
	}

	/// The trampoline of the closure type `ty`, `g.t<n>`, and the glue's function giving the
	/// table index of the C function of its signature, which calls it.
	fn closure(&mut self, ty: &Type, closure: &Closure) -> (String, String) {
		let holding = std::mem::replace(&mut self.holding, false);
		let abi = self.abi;
		let space = self.space.clone();
		let sig = abi.closure(closure);
		let Ty::Fn(c_params, c_ret) = &sig else {
			unreachable!("a closure is a function")
		};
		let (c_params, c_ret) = (c_params.clone(), (**c_ret).clone());
		let wasm = self.imported(&c_params, &c_ret);
		let k = match self.relays.iter().position(|r| *r == sig) {
			Some(k) => k,
			None => {
				self.relays.push(sig.clone());
				let k = self.relays.len() - 1;
				let name = format!("{space}_i_fn_{k}");
				let called = self.import_decl(&name, &c_params, &c_ret);
				let fn_ty = format!(
					"unsafe extern \"C\" fn(*mut c_void{}) -> {}",
					c_params.iter().map(|ty| format!(", {}", rs(ty))).collect::<String>(),
					rs(&c_ret)
				);
				let _ = write!(
					self.rust,
					"#[unsafe(no_mangle)]\npub extern \"C\" fn {space}_fn_{k}() -> usize {{\n\t{called} as {fn_ty} as usize\n}}\n\n"
				);
				// The import, which calls the trampoline the token names with the closure.
				let typed: Vec<String> = (wasm.iter())
					.map(|p| match p.strip_prefix('p').and_then(|n| n.parse::<usize>().ok()) {
						Some(n) => format!("{p}: {}", self.wasm_param(&c_params[n])),
						None => format!("{p}: number"),
					})
					.collect();
				let rest: Vec<&String> = wasm.iter().filter(|p| *p != "data").collect();
				let rest: String = rest.iter().map(|p| format!(", {p}")).collect();
				self.imports.insert(
					name,
					format!(
						"({}): {} => {{\n\t\tconst [t, f] = rt.find<[(...a: any[]) => any, unknown]>(data);\n\t\treturn t(f{rest});\n\t}}",
						typed.join(", "),
						self.wasm_ret(&c_ret)
					),
				);
				k
			}
		};
		// Node's is the function's address, which crosses as one.
		let address = match self.node {
			true => Ty::Fn(Vec::new(), Box::new(Ty::Void)),
			false => Ty::Int(Int::Usize),
		};
		let relay = self.index_fn(&format!("f{k}"), &format!("{space}_fn_{k}"), address);
		// The trampoline, per closure type, since two of one C signature may lift apart.
		let t = match self.trampolines.iter().position(|t| t == ty) {
			Some(t) => t,
			None => {
				self.trampolines.push(ty.clone());
				let t = self.trampolines.len() - 1;
				let module = std::mem::replace(&mut self.module, "glue".to_string());
				let tt = self.tt(ty);
				let mut lines = Vec::new();
				let mut lent = Vec::new();
				let mut args = Vec::new();
				for (n, (param, c)) in closure.params.iter().zip(&c_params).enumerate() {
					args.push(self.arg_in(param, c, &format!("p{n}"), &mut lines, &mut lent));
				}
				let call = format!("f({})", args.join(", "));
				let mut body = Vec::new();
				match &closure.err {
					_ if let Some(output) = abi.closure_output(closure) => {
						let set = self.slot_output(&output);
						body.push(format!("{set}(p{}, {call});", closure.params.len()));
					}
					None => self.outgoing(&closure.ok, &c_ret, &call, &mut body),
					// Its value goes to the out before last, and its error to the last.
					Some(err) => {
						let at = closure.params.len();
						body.push(format!("const v$ = {call};"));
						let mut ok = String::new();
						if closure.ok != Type::Unit {
							ok = format!(
								"{}\n",
								self.put(&closure.ok, "v$.value", &format!("p{at}"), Write::Return)
							);
						}
						let err_at = c_params.len() - 1;
						let error = self.put(err, "v$.error", &format!("p{err_at}"), Write::Return);
						let ok = indent(&format!("{ok}return 1;"));
						body.push(format!("if (v$.ok) {{\n{ok}\n}}\n{error}\nreturn 0;"));
					}
				}
				self.module = module;
				let typed: Vec<String> = std::iter::once(format!("f: {tt}"))
					.chain(wasm.iter().filter(|p| *p != "data").map(|p| {
						match p.strip_prefix('p').and_then(|n| n.parse::<usize>().ok()) {
							Some(n) => format!("{p}: {}", self.wasm_param(&c_params[n])),
							None => format!("{p}: number"),
						}
					}))
					.collect();
				let ret = self.wasm_ret(&c_ret);
				let code = closed(&lines, &body, &lent);
				self.helpers.insert(
					format!("t{t}"),
					format!(
						"export function t{t}({}): {ret} {{\n\treturn rt.out(\"a closure\", () => {{\n{}\n\t}});\n}}\n\n",
						typed.join(", "),
						indent(&indent(&code))
					),
				);
				t
			}
		};
		self.holding = holding;
		(relay, format!("g.t{t}"))
	}
}

/// Statements running `lines`, then `body`, closing each handle of `lent` after `body`.
fn closed(lines: &[String], body: &[String], lent: &[String]) -> String {
	let mut code: Vec<String> = lines.to_vec();
	match lent.is_empty() {
		true => code.extend(body.iter().cloned()),
		false => {
			let closes: Vec<String> = lent.iter().map(|l| format!("{l}[Symbol.dispose]();")).collect();
			code.push(format!(
				"try {{\n{}\n}} finally {{\n\t{}\n}}",
				indent(&body.join("\n")),
				closes.join("\n\t")
			));
		}
	}
	code.join("\n")
}

/// A constant's local name in `index.ts`: its own, but `URL`'s, which would shadow the global
/// `load` takes the module's URL by, so it is exported from `URL$`. Bundlers find the
/// module by `new URL(...)` written so, which `globalThis.URL` would hide from them.
fn constant_local(name: &str) -> String {
	match name {
		"URL" => format!("{name}$"),
		_ => name.to_string(),
	}
}

/// The names of a trait's methods, one scope's, in camel case as [`abi::named`] keeps them
/// apart, each with `$` appended if a reserved word or `close`.
fn method_names(methods: &[Function]) -> Vec<String> {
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

impl Gen<'_> {
	fn items(&mut self) {
		let abi = self.abi;
		let api = abi.api;
		self.names.insert("load".to_string(), "the binding's load".to_string());
		if !self.node {
			self.names
				.insert("unload".to_string(), "the binding's unload".to_string());
		}
		self.module = "index".to_string();
		// Constants are part of the compiled binding. A package using one missing
		// from the reduced build already requires the full library. The value
		// must still be present across every platform the binding serves.
		let platforms = api.targets.iter().enumerate().fold(self.mask, |mask, (i, target)| {
			if target.ends_with("@default") {
				mask & !(1 << i)
			} else {
				mask
			}
		});
		for constant in &api.constants {
			if constant.on.0 & platforms == 0 {
				continue;
			}
			// Node's one package serves each of its targets, and a constant compiles into its
			// TypeScript, so one only some have, or whose value differs by target, has no form
			// there yet.
			if self.node && constant.on.0 & platforms != platforms {
				self.errors.push(format!(
					"const `{}` is missing on the Node target(s) {}, so the one package serving every target has no form for it yet, which rust2-ffi should give it",
					constant.path.join("::"),
					api.named(rust2_ir::ir::On(platforms & !constant.on.0)).join(", "),
				));
				continue;
			}
			let name = abi::snake(self.bare(&abi.name(&constant.path))).to_uppercase();
			let name = abi::claim(
				&mut self.names,
				|n| RESERVED.contains(&n),
				&name,
				format!("const `{}`", constant.path.join("::")),
			);
			self.locked
				.insert(format!("const {}", constant.path.join("::")), name.clone());
			// Node's targets hold a `usize` of 64 bits, as `tt` types one.
			let literal = match constant.value {
				Literal::Int(Int::Usize, v) if self.node => Literal::Int(Int::U64, v),
				Literal::Int(Int::Isize, v) if self.node => Literal::Int(Int::I64, v),
				literal => literal,
			};
			let value = match literal {
				Literal::Bool(b) => b.to_string(),
				// Past a safe integer, the type's constructor of its halves, by the type and
				// not the sign: `i64::MAX` is a `std.i64`.
				Literal::Int(int @ (Int::U64 | Int::I64), v) if v.unsigned_abs() > (1 << 53) - 1 => {
					let bits = v as u64;
					match int {
						Int::I64 => format!("std.i64Of({}, {})", (bits >> 32) as u32 as i32, bits as u32),
						_ => format!("std.u64Of({}, {})", bits >> 32, bits as u32),
					}
				}
				Literal::Int(_, v) => v.to_string(),
			};
			let ty = match literal {
				Literal::Bool(_) => "boolean",
				Literal::Int(Int::U64, _) => "std.u64",
				Literal::Int(Int::I64, _) => "std.i64",
				Literal::Int(..) => "number",
			};
			let local = constant_local(&name);
			if local != name {
				self.out().renames.insert(local.clone(), name.clone());
			}
			let code = format!(
				"{}export const {local}: {ty} = {value};\n\n",
				docs(&constant.docs, constant.deprecated.as_deref(), "")
			);
			self.out().body.push_str(&code);
		}
		for i in 0..api.records.len() {
			self.record(i);
		}
		for i in 0..api.enums.len() {
			self.enumeration(i);
		}
		for i in 0..api.objects.len() {
			self.object(i);
		}
		for i in 0..api.callbacks.len() {
			self.callback(i);
		}
		self.module = "index".to_string();
		let mut taken = BTreeSet::new();
		let names = self.names(&api.functions, (None, None), |name| self.names.contains_key(name));
		for (function, name) in api.functions.iter().zip(&names) {
			if let Some(code) = self.function(function, (None, None), name, &mut taken) {
				self.module = "index".to_string();
				self.out().body.push_str(&code);
				self.out().body.push('\n');
			}
		}
		self.index_value_helpers(&mut taken);
	}

	/// Emit `asRef`/`asMut`/`intoRef`/`intoMut`/`cloneRef` helpers for non-Record/Enum types
	/// in `abi.values`, plus `strAsRef` and `bufAsRef`, into `index.ts`.
	fn index_value_helpers(&mut self, taken: &mut BTreeSet<String>) {
		self.module = "index".to_string();
		let values: Vec<(String, Type)> = self
			.abi
			.values
			.iter()
			.filter(|(_, ty)| !matches!(ty, Type::Record(_) | Type::Enum(_)) && self.here(self.abi.on(ty)))
			.map(|(stem, ty)| (stem.clone(), ty.clone()))
			.collect();
		for (stem, ty) in values {
			let bare = self.bare(&stem).to_string();
			self.emit_value_helpers(&stem, &ty, Some(&bare), taken);
		}
		if self.uses_str_ref {
			let name = abi::claim(
				&mut self.names,
				|n| RESERVED.contains(&n) || taken.contains(n),
				"strAsRef",
				"strAsRef".to_string(),
			);
			taken.insert(name.clone());
			self.out().body.push_str(&format!(
				"/** Own a Rust UTF-8 buffer copy of `text` as a disposable `std.StrRef` (`&str`). */\nexport function {name}(text: std.Str): std.OwnedStrRef {{\n\treturn rt.strAsRef(text);\n}}\n\n"
			));
		}
		if self.uses_bytes_ref {
			let name = abi::claim(
				&mut self.names,
				|n| RESERVED.contains(&n) || taken.contains(n),
				"bufAsRef",
				"bufAsRef".to_string(),
			);
			taken.insert(name.clone());
			self.out().body.push_str(&format!(
				"/** Own a Rust buffer copy of `data` as a disposable `std.ReadonlyBytes` (`&[u8]`). */\nexport function {name}(data: Uint8Array | std.Bytes): std.OwnedReadonlyBytes {{\n\treturn rt.bufAsRef(data);\n}}\n\n"
			));
		}
	}

	/// Emit `asRef`/`asMut`/`intoRef`/`intoMut`/`cloneRef` helpers for a Record or Enum in
	/// `abi.values`, into its own module.
	fn value_helpers_for(&mut self, ty: &Type, taken: &mut BTreeSet<String>) {
		let stem = self.abi.value_stem(ty);
		if self.abi.values.contains_key(&stem) && self.here(self.abi.on(ty)) {
			self.emit_value_helpers(&stem, ty, None, taken);
		}
	}

	/// Emit the Rust-owned borrow constructors and clone helper for one `(stem, ty)` entry in
	/// `abi.values`. When `index_prefix` is `None`, emits into the type's own module; when
	/// `Some(bare)`, emits into `index.ts` prefixed by `bare`.
	fn emit_value_helpers(&mut self, stem: &str, ty: &Type, index_prefix: Option<&str>, taken: &mut BTreeSet<String>) {
		let abi = self.abi;
		let c_ty = abi.ty(ty);
		let ref_c = Ty::Ref(abi::join(stem, "ref"));
		let mut_c = Ty::Ref(abi::join(stem, "mut"));
		let free_name = format!("{stem}_ref_free");
		self.called(&free_name, std::slice::from_ref(&ref_c), &Ty::Void);
		let consume = abi.value_status(ty);
		let (shared_suffix, exclusive_suffix) = abi.value_conversions(ty);
		let on = abi.on(ty);
		let module_name = self.module.clone();
		let claim_member = |g: &mut Self, taken: &mut BTreeSet<String>, suffix: &str| -> String {
			match index_prefix {
				Some(bare) => {
					let base = camel(&format!("{bare}_{suffix}"));
					let claimed = abi::claim(
						&mut g.names,
						|n| RESERVED.contains(&n) || taken.contains(n),
						&base,
						format!("{bare}_{suffix}"),
					);
					taken.insert(claimed.clone());
					claimed
				}
				None => {
					let mut member = camel(suffix);
					while taken.contains(&member) {
						member.push('_');
					}
					taken.insert(member.clone());
					member
				}
			}
		};
		let value_param_t = self.param_t(ty);
		let is_slice = matches!(ty, Type::List(Collection::Slice, _));
		for (suffix, m, ret_c) in [
			(shared_suffix, Mutability::Not, ref_c.clone()),
			(exclusive_suffix, Mutability::Mut, mut_c),
		] {
			if m == Mutability::Mut && !abi::mutable_value(ty) {
				continue;
			}
			let member = claim_member(self, taken, suffix);
			let fn_name = format!("{stem}_{suffix}");
			let host = match index_prefix {
				Some(_) => member.clone(),
				None => format!("{module_name}.{member}"),
			};
			self.hosts.insert(fn_name.clone(), host.clone());
			let sig = Sig {
				name: fn_name,
				params: std::iter::once(("value".to_string(), c_ty.clone()))
					.chain(consume.then(|| ("status".to_string(), Ty::Out(Box::new(Ty::Status)))))
					.collect(),
				ret: ret_c,
			};
			let mut lines = vec![self.pass_with(ty, &c_ty, "value", "a$", Write::Read)];
			let Ret::At(rp) = self.invoke(&sig, vec!["a$".to_string()], &mut lines) else {
				unreachable!("value borrow conversion returns std_ref through sret")
			};
			let ret_t = self.owned_ref_t(m, ty);
			let make = match (m, is_slice) {
				(Mutability::Not, true) => {
					let Type::List(_, item) = ty else { unreachable!() };
					let item_t = self.slice_elem_t(item, false);
					format!("rt.ownedSliceGet<{item_t}>({rp}, \"{free_name}\", \"{stem}\", value.length)")
				}
				(Mutability::Not, false) => {
					let inner_t = self.value_ref_inner_t(ty, false);
					format!("rt.ownedRefGet<{inner_t}>({rp}, \"{free_name}\", \"{stem}\")")
				}
				(Mutability::Mut, _) => {
					let inner_t = self.value_ref_inner_t(ty, true);
					format!("rt.ownedRefMutGet<{inner_t}>({rp}, \"{free_name}\", \"{stem}\")")
				}
			};
			lines.push(format!("return {make};"));
			let body = self.frame(&lines);
			let body = match self.lacks(on, &host) {
				Some(check) => format!("\t{check}\n{body}"),
				None => body,
			};
			let doc = match (m, consume) {
				(Mutability::Not, false) => {
					"Own a Rust value node for a checked shared borrow, freed by `[Symbol.dispose]`."
				}
				(Mutability::Mut, false) => {
					"Own a Rust value node for a checked mutable borrow, freed by `[Symbol.dispose]`."
				}
				(Mutability::Not, true) => {
					"Move handles into a Rust value node for a checked shared borrow, freed by `[Symbol.dispose]`."
				}
				(Mutability::Mut, true) => {
					"Move handles into a Rust value node for a checked mutable borrow, freed by `[Symbol.dispose]`."
				}
			};
			self.out().body.push_str(&format!(
				"/** {doc} */\nexport function {member}(value: {value_param_t}): {ret_t} {{\n{body}\n}}\n\n"
			));
		}
		if abi.clone_value(ty) {
			let member = claim_member(self, taken, "clone_ref");
			let fn_name = format!("{stem}_clone_ref");
			let host = match index_prefix {
				Some(_) => member.clone(),
				None => format!("{module_name}.{member}"),
			};
			self.hosts.insert(fn_name.clone(), host.clone());
			let sig = Sig {
				name: fn_name,
				params: vec![
					("value".to_string(), ref_c),
					("status".to_string(), Ty::Out(Box::new(Ty::Status))),
				],
				ret: c_ty,
			};
			let lent = Lent::Value(ty.clone());
			let param_t = self.ref_t(Mutability::Not, &lent);
			let ret_t = self.returned_t(ty);
			let mut lines = vec![self.pass_ref(Mutability::Not, &lent, "a$", "self")];
			let ret = self.invoke(&sig, vec!["a$".to_string()], &mut lines);
			let value = self.result(ty, &ret);
			lines.push(format!("return {value};"));
			let body = self.frame(&lines);
			let body = match self.lacks(on, &host) {
				Some(check) => format!("\t{check}\n{body}"),
				None => body,
			};
			self.out().body.push_str(&format!(
				"/** Clone an owned value from a checked borrow. */\nexport function {member}(self: {param_t}): {ret_t} {{\n{body}\n}}\n\n"
			));
		}
	}

	/// Start the module of the type `name`, writing its declaration.
	fn start(&mut self, name: &str, declaration: String) {
		self.module = name.to_string();
		let module = self.out();
		module.exports.insert(name.to_string());
		module.body.push_str(&declaration);
	}

	/// Each method of a type, into its module.
	fn methods(&mut self, methods: &[Function], owner: &Ty, ty: &Type, taken: &mut BTreeSet<String>) {
		let module = self.module.clone();
		let names = self.names(methods, (Some(owner), Some(ty)), |name| taken.contains(name));
		for (method, name) in methods.iter().zip(&names) {
			if let Some(code) = self.function(method, (Some(owner), Some(ty)), name, taken) {
				self.module = module.clone();
				self.out().body.push_str(&code);
				self.out().body.push('\n');
			}
		}
		self.module = module;
	}

	fn record(&mut self, i: usize) {
		let abi = self.abi;
		let record = &abi.api.records[i];
		if !self.here(record.on) {
			return;
		}
		let c = abi.record(i);
		let name = self.class(&c);
		let rust = abi.api.rust(&record.path, &record.args);
		let ty = Type::Record(i);
		self.module = name.clone();
		let declaration = match &record.opaque {
			Some(_) => {
				let text = format!(
					"{rust}\n\nIts bytes, which only Rust makes or reads: copy it, but never make one.\n\n{}",
					record.docs
				);
				format!(
					"{}export type {name} = rt.Opaque<\"{name}\">;\n\n",
					docs(&text, record.deprecated.as_deref(), "")
				)
			}
			None => {
				let fields: Vec<String> = (record.fields.iter().zip(field_names(&record.fields)))
					.map(|(f, name)| {
						rust2_c::keys::field(&mut self.locked, &record.shown, &f.name, &name);
						format!(
							"{}\t{name}: {};\n",
							docs(&f.docs, f.deprecated.as_deref(), "\t"),
							self.tt(&f.ty)
						)
					})
					.collect();
				let text = format!("{rust}\n\n{}", record.docs);
				format!(
					"{}export type {name} = {{\n{}}};\n\n",
					docs(&text, record.deprecated.as_deref(), ""),
					fields.concat()
				)
			}
		};
		self.start(&name, declaration);
		let mut taken = BTreeSet::new();
		self.traits(&ty, &c, record.traits, record.on, &mut taken);
		self.methods(&record.methods, &Ty::Struct(c.clone()), &ty, &mut taken);
		self.value_helpers_for(&ty, &mut taken);
	}

	fn enumeration(&mut self, i: usize) {
		let abi = self.abi;
		let e = &abi.api.enums[i];
		if !self.here(e.on) {
			return;
		}
		let c = abi.enumeration(i);
		let name = self.class(&c);
		let rust = abi.api.rust(&e.path, &e.args);
		let ty = Type::Enum(i);
		self.module = name.clone();
		let here: Vec<_> = e.variants.iter().filter(|v| self.here(v.on)).collect();
		// Each variant is its tag, the string of its Rust name.
		for variant in &here {
			rust2_c::keys::variant(&mut self.locked, &e.shown, &variant.name, &variant.name);
		}
		let variants: Vec<String> = match e.plain() {
			true => here.iter().map(|v| format!("\"{}\"", v.name)).collect(),
			false => {
				let mut cases = Vec::new();
				for variant in here {
					let mut fields = vec![format!("tag: \"{}\"", variant.name)];
					for (field, name) in variant.fields.iter().zip(variant_fields(&variant.fields)) {
						rust2_c::keys::variant_field(&mut self.locked, &e.shown, &variant.name, &field.name, &name);
						fields.push(format!("{name}: {}", self.tt(&field.ty)));
					}
					cases.push(format!("{{ {} }}", fields.join("; ")));
				}
				cases
			}
		};
		let union = match variants.is_empty() {
			true => "never".to_string(),
			false => format!("\n\t| {}", variants.join("\n\t| ")),
		};
		let text = format!("{rust}\n\n{}", e.docs);
		self.start(
			&name,
			format!(
				"{}export type {name} = {union};\n\n",
				docs(&text, e.deprecated.as_deref(), "")
			),
		);
		let mut taken = BTreeSet::new();
		self.traits(&ty, &c, e.traits, e.on, &mut taken);
		self.methods(&e.methods, &abi.ty(&ty), &ty, &mut taken);
		self.value_helpers_for(&ty, &mut taken);
	}

	fn object(&mut self, i: usize) {
		let abi = self.abi;
		let object = &abi.api.objects[i];
		if !self.here(object.on) {
			return;
		}
		let c = abi.object(i);
		let name = self.class(&c);
		let rust = abi.api.rust(&object.path, &object.args);
		let ty = Type::Object(i);
		self.module = name.clone();
		let text = format!(
			"{rust}\n\nA handle to it: `[Symbol.dispose]` drops it, as does the garbage collector one never disposed.\n\n{}",
			object.docs
		);
		self.start(
			&name,
			format!(
				"{}export type {name} = rt.Handle<\"{name}\">;\n\n",
				docs(&text, object.deprecated.as_deref(), "")
			),
		);
		let owner = Ty::Handle {
			name: c.clone(),
			constant: false,
		};
		let mut taken = BTreeSet::new();
		self.traits(&ty, &c, object.traits, object.on, &mut taken);
		self.methods(&object.methods, &owner, &ty, &mut taken);
		// After the methods, so a Rust method keeps its name before an adapter.
		for method in &object.methods {
			self.stream(method, &owner, &ty, &mut taken);
		}
	}

	/// The adapter of a stream's `next`, if `method` is one, beside it: `values`, an async
	/// iterator, as a `ReadableStream`'s.
	fn stream(&mut self, method: &Function, owner: &Ty, ty: &Type, taken: &mut BTreeSet<String>) {
		let Some(item) = method.stream() else { return };
		// The `next` this calls, as `function` named it; none where it is not on this target.
		let Some(next) = self.locked.get(&rust2_c::keys::function_key(method)).cloned() else {
			return;
		};
		let next = match RESERVED.contains(&next.as_str()) {
			true => format!("{next}$"),
			false => next,
		};
		let mut member = "values".to_string();
		while taken.contains(&member) {
			member.push('_');
		}
		taken.insert(member.clone());
		self.locked.insert(
			format!("{} / stream", rust2_c::keys::function_key(method)),
			member.clone(),
		);
		let self_t = match self.abi.twin(method, Some(owner)).and_then(|t| t.receiver) {
			Some(lent) => {
				let m = match method.receiver {
					Some(Receiver::Mut) => Mutability::Mut,
					_ => Mutability::Not,
				};
				self.ref_t(m, &lent)
			}
			None => self.tt(ty),
		};
		let item = strip_refs(item);
		// Typed as inside `next`'s return, where a direct `Vec<u8>` also lends.
		let item_t = match lends(&item) {
			true => "std.Bytes".to_string(),
			false => self.inner_t(&item, Position::Output),
		};
		let none = none_of(&item);
		let (item_t, end) = match &method.err {
			Some(err) => {
				let err_t = self.err_t(&strip_refs(err), Position::Output);
				let item_t = format!("std.Result<{}, {err_t}>", self.value(&item, &item_t));
				(item_t, "then its `Err` last, if it fails")
			}
			None => (item_t, "until it gives `None`"),
		};
		let text = format!(
			"The items of `{next}`, each by a call of it once asked for, {end}: nothing is read \
			ahead, so a loop left early leaves the next item to the next call. `return`, while a \
			`{next}` pends, cancels it in Rust, which loses an item only where `{next}` dropped \
			does."
		);
		let code = format!(
			"{}export function {member}(self: {self_t}): std.Stream<{item_t}> {{\n\treturn std.values(() => {next}(self), {none}, {});\n}}\n\n",
			docs(&text, method.deprecated.as_deref(), ""),
			method.err.is_some()
		);
		self.out().body.push_str(&code);
	}

	/// The TypeScript type of what a function returns: a waker Rust returns is one
	/// JavaScript can wake and drop, unlike the function a parameter takes.
	fn returned_t(&mut self, ty: &Type) -> String {
		match ty {
			Type::Waker => "std.Waker".to_string(),
			ty if lends(ty) => "std.Bytes".to_string(),
			Type::Option(inner) if lends(inner) => "std.Bytes | undefined".to_string(),
			_ => self.type_at(ty, Position::Output),
		}
	}

	/// A direct return also lends a byte vector or slice, which inside a value is an array.
	fn returned(&mut self, ty: &Type, p: &str) -> String {
		match ty {
			ty if lends(ty) => format!("rt.returnedBytes({p})"),
			Type::Option(inner) if lends(inner) => format!("(rt.isNone({p}) ? undefined : rt.returnedBytes({p}))"),
			_ => self.get(ty, p, true),
		}
	}

	/// The TypeScript type a promise of a future of a value of `output` resolves to: a
	/// `std.Result` for a `Result`.
	fn resolved_t(&mut self, output: &FutureOutput) -> String {
		let ok_t = self.param_t(&output.ok);
		match &output.err {
			Some(err) => {
				let err_t = self.err_t(err, Position::Shared);
				format!("std.Result<{}, {err_t}>", self.value(&output.ok, &ok_t))
			}
			None => ok_t,
		}
	}

	/// A closure or ready poll sets its output through the same checked call.
	/// Define the helper once, including when the two share a slot type.
	fn slot_output(&mut self, output: &FutureOutput) -> String {
		let abi = self.abi;
		let stem = abi.output(output);
		let name = format!("v_{}", self.bare(&stem));
		if self.helpers.contains_key(&name) {
			return format!("g.{name}");
		}
		let module = std::mem::replace(&mut self.module, "glue".to_string());
		let holding = self.holding;
		let value_t = self.resolved_t(output);
		let set = abi.slot_set(output);
		let body = match (&output.err, abi.slot_fail(output)) {
			(Some(err), Some(fail)) => {
				let set = self.setter(&set, &output.ok, "v.value");
				let fail = self.setter(&fail, err, "v.error");
				format!("if (v.ok) {{\n{}\n}} else {{\n{}\n}}", indent(&set), indent(&fail))
			}
			_ => self.setter(&set, &output.ok, "v"),
		};
		let slot_t = self.wasm_param(&Ty::Slot(Abi::output_slot(&stem)));
		self.helpers.insert(
			name.clone(),
			format!(
				"export function {name}(slot: {slot_t}, v$: unknown): void {{\n\tconst v = v$ as {value_t};\n{}\n}}\n\n",
				indent(&body)
			),
		);
		self.module = module;
		self.holding = holding;
		format!("g.{name}")
	}

	/// Statements calling the setter `sig` with `slot` and the value `e` of `ty`, as a call
	/// passes a parameter taken by value, in a frame of their own.
	fn setter(&mut self, sig: &Sig, ty: &Type, e: &str) -> String {
		self.holding = self.node && self.lowers(sig);
		let mut lines = Vec::new();
		let mut args = vec!["slot".to_string()];
		if *ty != Type::Unit {
			let (_, c) = &sig.params[1];
			lines.push(self.pass(ty, c, e, "a$"));
			if self.shares(ty) {
				lines.push("rt.shareAll();".to_string());
			}
			args.push("a$".to_string());
		}
		self.holding = false;
		self.invoke(sig, args, &mut lines);
		// Node's addon runs it at once, as nothing it does waits on JavaScript.
		if let Some(sig) = self.calls.get_mut(&sig.name) {
			sig.direct = true;
		}
		match self.framed {
			true => wrap(&lines),
			false => lines.join("\n"),
		}
	}

	/// The TypeScript type of a parameter: bytes may also be a `std.Bytes` a call returned,
	/// which passes back with no copy.
	fn param_t(&mut self, ty: &Type) -> String {
		match ty {
			ty if lends(ty) => "Uint8Array | std.Bytes".to_string(),
			Type::Option(inner) if lends(inner.base()) => "Uint8Array | std.Bytes | undefined".to_string(),
			Type::Box(inner) | Type::Ref(_, inner) => self.param_t(inner),
			_ => self.tt(ty),
		}
	}

	fn callback(&mut self, i: usize) {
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

	/// The functions a type's std traits export, into its module: `Display` is `toString`,
	/// `Debug` `debug`, `Clone` an object's `clone`, `PartialEq` `eq`, with `Hash` `hash`,
	/// and `Default` `default`.
	fn traits(
		&mut self,
		ty: &Type,
		c: &str,
		t: rust2_ir::ir::Traits,
		on: rust2_ir::ir::On,
		taken: &mut BTreeSet<String>,
	) {
		let c_ = rust2_c::abi::stem(c);
		let abi = self.abi;
		let name = self.tt(ty);
		let object = matches!(ty, Type::Object(_));
		let use_ref = matches!(ty, Type::Object(i) if abi.refable(*i));
		let homed_ref = match ty {
			Type::Object(i) if use_ref && self.node && !abi.api.objects[*i].send => "_homed",
			_ => "",
		};
		let ref_param = match use_ref {
			true => format!("std.Ref<{name}>"),
			false => name.clone(),
		};
		let c_ty = abi.ty(ty);
		let recv = match (use_ref, object) {
			(true, _) => Ty::Ref(abi::join(c, "ref")),
			(false, true) => Ty::Handle {
				name: c.to_string(),
				constant: true,
			},
			(false, false) => Ty::In(Box::new(c_ty.clone())),
		};
		let status = use_ref || abi.value_status(ty);
		// Each names the call by its member.
		for (suffix, member) in [
			("to_string", "toString"),
			("debug", "debug"),
			("clone", "clone"),
			("eq", "eq"),
			("hash", "hash"),
			("cmp", "cmp"),
			("partial_cmp", "partialCmp"),
		] {
			let host = format!("{}.{member}", self.class(c));
			self.hosts.insert(format!("{c_}_{suffix}"), host.clone());
			if use_ref {
				self.hosts.insert(format!("{c_}_{suffix}_ref"), host.clone());
				if !homed_ref.is_empty() {
					self.hosts.insert(format!("{c_}_{suffix}_ref_homed"), host);
				}
			}
		}
		// The signature of the trait's C function `what`, taking `params`, then a status if
		// its receiver's handles are checked.
		let sig = |what: &str, params: &[&Ty], ret: Ty, status: bool| Sig {
			name: format!("{c_}_{what}"),
			params: (params.iter().map(|ty| (String::new(), (*ty).clone())))
				.chain(status.then(|| ("status".to_string(), Ty::Out(Box::new(Ty::Status)))))
				.collect(),
			ret,
		};
		let ref_what = |what: &str| -> String {
			match use_ref {
				true => format!("{what}_ref{homed_ref}"),
				false => what.to_string(),
			}
		};
		// The statements passing `e` as the receiver, making `local`.
		let this = |g: &mut Self, e: &str, local: &str| -> String {
			match (use_ref, object) {
				(true, _) => {
					let Type::Object(i) = *ty else {
						unreachable!("use_ref is only set on refable objects")
					};
					g.pass_ref(Mutability::Not, &Lent::Object(i), local, e)
				}
				(false, true) => format!("const {local} = {};", g.lower(ty, e)),
				(false, false) => {
					let l = g.layout(&c_ty);
					let put = g.put(ty, e, local, Write::Read);
					format!("const {local} = rt.alloc({}, {});\n{put}", l.size.max(1), l.align)
				}
			}
		};
		// Each function emitted for the trait `t` as `member`, recorded as the trait's.
		let mut emit =
			|g: &mut Self, t: &str, member: &str, doc: &str, params: &str, ret_t: &str, body: Vec<String>| {
				rust2_c::keys::trait_member(&mut g.locked, abi.api.shown(ty), t, member);
				taken.insert(member.to_string());
				let (local, rename) = match RESERVED.contains(&member) {
					true => (format!("{member}$"), true),
					false => (member.to_string(), false),
				};
				let body = g.frame(&body);
				let body = match g.lacks(on, &format!("{name}.{member}")) {
					Some(check) => format!("\t{check}\n{body}"),
					None => body,
				};
				let code = format!("/** {doc} */\nexport function {local}({params}): {ret_t} {{\n{body}\n}}\n\n");
				let module = g.out();
				module.body.push_str(&code);
				if rename {
					module.renames.insert(local, member.to_string());
				}
			};
		let text = |g: &mut Self, what: &str| -> Vec<String> {
			let mut lines = vec![this(g, "self", "a$")];
			let ret = g.invoke(
				&sig(&ref_what(what), &[&recv], Ty::Buf, status),
				vec!["a$".to_string()],
				&mut lines,
			);
			// The language's own string, as `toString` and `debug` are in every binding,
			// decoded straight from Rust's buffer rather than through a `std.Str`.
			let Ret::At(p) = ret else {
				unreachable!("a returned buffer comes back through sret")
			};
			lines.push(format!("return rt.text({p});"));
			lines
		};
		if t.display {
			let body = text(self, "to_string");
			emit(
				self,
				"Display",
				"toString",
				"Rust's `Display` form.",
				&format!("self: {ref_param}"),
				"string",
				body,
			);
		}
		if t.debug {
			let body = text(self, "debug");
			emit(
				self,
				"Debug",
				"debug",
				"Rust's `Debug` form.",
				&format!("self: {ref_param}"),
				"string",
				body,
			);
		}
		if object && t.clone {
			let mut lines = vec![this(self, "self", "a$")];
			let ret_handle = Ty::Handle {
				name: c.to_string(),
				constant: false,
			};
			let ret = self.invoke(
				&sig(&ref_what("clone"), &[&recv], ret_handle, status),
				vec!["a$".to_string()],
				&mut lines,
			);
			let value = self.result(ty, &ret);
			lines.push(format!("return {value};"));
			emit(
				self,
				"Clone",
				"clone",
				"A new handle to a clone.",
				&format!("self: {ref_param}"),
				&name,
				lines,
			);
		}
		let plain = matches!(ty, Type::Enum(i) if abi.api.enums[*i].plain());
		if t.eq && !plain {
			let mut lines = vec![this(self, "a", "a$"), this(self, "b", "b$")];
			let args = vec!["a$".to_string(), "b$".to_string()];
			let ret = self.invoke(
				&sig(&ref_what("eq"), &[&recv, &recv], Ty::Bool, status),
				args,
				&mut lines,
			);
			let value = self.result(&Type::Bool, &ret);
			lines.push(format!("return {value};"));
			emit(
				self,
				"PartialEq",
				"eq",
				"Rust's `PartialEq`.",
				&format!("a: {ref_param}, b: {ref_param}"),
				"boolean",
				lines,
			);
			if t.hash {
				let mut lines = vec![this(self, "self", "a$")];
				let u64 = Ty::Int(Int::U64);
				let ret = self.invoke(
					&sig(&ref_what("hash"), &[&recv], u64, status),
					vec!["a$".to_string()],
					&mut lines,
				);
				let value = self.result(&Type::Int(Int::U64), &ret);
				lines.push(format!("return {value};"));
				emit(
					self,
					"Hash",
					"hash",
					"Rust's `Hash`, which values Rust calls equal share.",
					&format!("self: {ref_param}"),
					"std.u64",
					lines,
				);
			}
		}
		// Rust's `partial_cmp`, -1, 0, 1, or 2 when unordered, as `partialCmp`, undefined when
		// unordered, and with `Ord` its `cmp`, the shape `Array.prototype.sort` takes. A plain
		// enum's too: its numbers order as its discriminants, which only a derived order follows.
		for &(_, suffix) in rust2_c::header::comparisons(t.ord) {
			let mut lines = vec![this(self, "a", "a$"), this(self, "b", "b$")];
			let args = vec!["a$".to_string(), "b$".to_string()];
			let i8 = Ty::Int(Int::I8);
			let ret = self.invoke(&sig(&ref_what(suffix), &[&recv, &recv], i8, status), args, &mut lines);
			let value = self.result(&Type::Int(Int::I8), &ret);
			let (t, member, doc, ret_t) = match suffix {
				"cmp" => {
					lines.push(format!("return {value};"));
					(
						"Ord",
						"cmp",
						"Rust's `Ord`: -1, 0, or 1 as `a` is less than, equal to, or greater than `b`.",
						"number",
					)
				}
				_ => {
					lines.push(format!("const c$ = {value};"));
					lines.push("return c$ === 2 ? undefined : c$;".to_string());
					(
						"PartialOrd",
						"partialCmp",
						"Rust's `PartialOrd`: -1, 0, or 1 as `a` is less than, equal to, or greater than `b`, or undefined when the two are unordered.",
						"number | undefined",
					)
				}
			};
			emit(
				self,
				t,
				member,
				doc,
				&format!("a: {ref_param}, b: {ref_param}"),
				ret_t,
				lines,
			);
		}
		if t.default {
			let ret_c = match object {
				true => Ty::Handle {
					name: c.to_string(),
					constant: false,
				},
				false => c_ty.clone(),
			};
			// Node's makes a value that is not `Send` on a home, as a call may run on a worker
			// while JavaScript's thread serves what Rust's other threads call.
			let what = match self.node && abi.unsent(ty) {
				true => "default_homed",
				false => "default",
			};
			let mut lines = Vec::new();
			let ret = self.invoke(&sig(what, &[], ret_c, false), Vec::new(), &mut lines);
			let value = self.result(ty, &ret);
			lines.push(format!("return {value};"));
			emit(self, "Default", "default", "Rust's `Default`.", "", &name, lines);
		}
	}
}

impl Gen<'_> {
	/// The body of `lines`, indented, in a frame of the stack unless Node's call [`Gen::invoke`]
	/// wrote last takes none.
	fn frame(&self, lines: &[String]) -> String {
		match self.framed {
			true => indent(&wrap(lines)),
			false => indent(&lines.join("\n")),
		}
	}
}

/// Statements running `lines` in a call's frame, which gives back what it took.
fn wrap(lines: &[String]) -> String {
	format!(
		"const m$ = rt.enter();\ntry {{\n{}\n}} finally {{\n\trt.leave(m$);\n}}",
		indent(&lines.join("\n"))
	)
}

impl Gen<'_> {
	/// The name each of `functions` takes as a member of `owner` (whose IR type is
	/// `owner_ty`) if it has one, or at the top level, apart from each other and from what
	/// `taken` holds, as [`abi::named`] keeps a scope's: a constant's in upper case, and each
	/// other's in camel case. One not on this target takes none.
	fn names(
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

	/// `function`'s TypeScript form `member`, of `owner` (whose IR type is `owner_ty`) if it
	/// has one, which `taken` then holds.
	fn function(
		&mut self,
		function: &Function,
		(owner, owner_ty): (Option<&Ty>, Option<&Type>),
		member: &str,
		taken: &mut BTreeSet<String>,
	) -> Option<String> {
		let abi = self.abi;
		if !self.here(function.on) {
			return None;
		}
		let module = self.module.clone();
		// Prefer C's checked `_ref` twin whenever one exists; fall back to `handed_back` or
		// the plain export only where no twin exists (such as `lends_mut`, unsent futures, or
		// unrefable objects).
		let twin = abi.twin(function, owner);
		let (handed, twin_receiver, twin_params, twin_returns, export, call_name) = match twin {
			Some(twin) => {
				let export = match self.node {
					true => twin.export.on_home(),
					false => twin.export,
				};
				let name = export.call.name.clone();
				(None, twin.receiver, twin.params, twin.returns, export, name)
			}
			None => {
				// A value is copied into JavaScript, so its `&mut self` method returns it as the call
				// left it, calling the C function in place on a copy the glue hands back.
				let handed = (owner.zip(owner_ty)).and_then(|(owner, ty)| abi.handed_back(function, owner, ty));
				let (handed, export, call_name) = match handed {
					Some((back, export, handed)) => {
						// Node's runs the method on a home where a value that is not `Send` may escape
						// it, as a plain call does below.
						let handed = match self.node {
							true => handed.on_home(),
							false => handed,
						};
						let name = format!("{}_h_{}", self.space, self.bare(&export.call.name));
						let decls: Vec<String> = (export.call.params.iter().enumerate())
							.map(|(n, (_, ty))| format!("p{n}: {}", rs(ty)))
							.collect();
						let args: Vec<String> = (0..export.call.params.len()).map(|n| format!("p{n}")).collect();
						let _ = write!(
							self.rust,
							"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}({}) -> {} {{\n\t{}\n}}\n\n",
							decls.join(", "),
							rs(&export.call.ret),
							handed.call(&args)
						);
						(Some(back), export, name)
					}
					None => {
						// Node's, by a twin that runs it on a home if a value that is not `Send` may
						// escape it, as a call may run on a worker while JavaScript's thread
						// serves what Rust's other threads call.
						let export = match self.node {
							true => abi.export(function, owner).on_home(),
							false => abi.export(function, owner),
						};
						let name = export.call.name.clone();
						(None, export, name)
					}
				};
				(handed, None, Vec::new(), Vec::new(), export, call_name)
			}
		};
		let function = handed.as_ref().unwrap_or(function);
		let c_name = export.call.name.clone();
		let member = match owner {
			None => abi::claim(
				&mut self.names,
				|_| false,
				member,
				format!("fn `{}`", function.path.join("::")),
			),
			Some(_) => {
				let mut member = member.to_string();
				while taken.contains(&member) {
					member.push('_');
				}
				member
			}
		};

		taken.insert(member.clone());
		rust2_c::keys::function(&mut self.locked, function, &member);
		// Its TypeScript name, which a failed check's error names each of its calls by.
		let host = match owner {
			Some(Ty::Struct(c) | Ty::Enum(c) | Ty::Handle { name: c, .. }) => format!("{}.{member}", self.class(c)),
			_ => member.clone(),
		};
		let future = export.future.iter().flat_map(|f| [&f.start.name, &f.poll.name]);
		for c in [&c_name, &call_name].into_iter().chain(future) {
			self.hosts.insert(c.clone(), host.clone());
		}
		if export.call.status().is_some() && abi::holds(function) {
			self.holders.insert(export.held.clone(), abi::holder(function, &host));
		}
		let local = match RESERVED.contains(&member.as_str()) {
			true => format!("{member}$"),
			false => member.clone(),
		};

		let receiver = function.receiver.filter(|_| owner.is_some());
		self.holding = self.node && self.lowers(export.future.as_ref().map_or(&export.call, |f| &f.start));
		let mut params = Vec::new();
		let mut lines = Vec::new();
		let mut gives = Vec::new();
		// Node's handles a lowering that may run JavaScript is beside, read after it: none
		// is then closed, or its index taken by another, before the addon holds it.
		let mut opens = Vec::new();
		let mut args = Vec::new();
		let mut c_params = export.call.params.iter();
		if let Some(recv_kind) = receiver {
			let (_, c) = c_params.next().expect("a method has its receiver");
			let ty = owner_ty.expect("a method has its type").clone();
			if let Some(lent) = &twin_receiver {
				let m = match recv_kind {
					Receiver::Mut => Mutability::Mut,
					_ => Mutability::Not,
				};
				let t = self.ref_t(m, lent);
				params.push(format!("self: {t}"));
				let line = self.pass_ref(m, lent, "self$", "self");
				match self.holding && matches!(lent, Lent::Object(_)) {
					true => opens.push(line),
					false => lines.push(line),
				}
			} else {
				let t = self.tt(&ty);
				params.push(format!("self: {t}"));
				match c {
					Ty::Handle { .. } => {
						let line = format!("const self$ = {};", self.lower(&ty, "self"));
						match self.holding {
							true => opens.push(line),
							false => lines.push(line),
						}
					}
					Ty::In(inner) => {
						let l = self.layout(inner);
						let put = self.put(
							&ty,
							"self",
							"self$",
							if handed.is_some() { Write::View } else { Write::Read },
						);
						lines.push(format!(
							"const self$ = rt.alloc({}, {});\n{put}",
							l.size.max(1),
							l.align
						));
					}
					other => unreachable!("a receiver is {other:?}"),
				}
			}
			args.push("self$".to_string());
		}
		// Distinct from each other, and from the receiver's `self`.
		let receiving = receiver.is_some();
		let names = abi::distinct(&function.params, param_name, |name| receiving && name == "self");
		let mut writes = Vec::new();
		for (k, (param, name)) in function.params.iter().zip(&names).enumerate() {
			let (_, c) = c_params.next().expect("each parameter has its C one");
			let a = format!("a{k}$");
			if let Some(lent) = twin_params.get(k).and_then(|l| l.as_ref()) {
				match c {
					Ty::View(view_name) => {
						let inner = param.ty.base();
						let t = self.view_param_t(inner);
						params.push(format!("{name}: {t}"));
						lines.push(self.pass_view(view_name, inner, &a, name));
					}
					_ => {
						let m = match &param.ty {
							Type::Ref(m, _) => *m,
							_ => Mutability::Not,
						};
						let t = self.ref_t(m, lent);
						params.push(format!("{name}: {t}"));
						let line = self.pass_ref(m, lent, &a, name);
						match self.holding && matches!(lent, Lent::Object(_)) {
							true => opens.push(line),
							false => lines.push(line),
						}
					}
				}
				args.push(a);
				continue;
			}
			// A value passed for `&mut`, in a place that takes what Rust writes back.
			if param.ty.written() {
				let inner = param.ty.base();
				let t = self.tt(inner);
				params.push(format!("{name}: std.Place<{t}>"));
				let value = format!("{name}.v");
				let line = self.pass(inner, c, &value, &a);
				match self.holding && matches!(c, Ty::Handle { .. }) {
					true => opens.push(line),
					false => lines.push(line),
				}
				args.push(a);
				let out = Abi::written(function, &abi::escape(&param.name));
				let read = self.get(inner, &format!("o_{out}"), true);
				writes.push(format!("{value} = {read};"));
				continue;
			}
			if matches!(c, Ty::StaticStr | Ty::StaticBytes) {
				let kind = if *c == Ty::StaticStr {
					"StaticStr"
				} else {
					"StaticBytes"
				};
				params.push(format!("{name}: std.{kind}"));
				let l = self.layout(c);
				lines.push(format!(
					"const {a} = rt.alloc({}, {});\nrt.put{kind}({a}, {name});",
					l.size, l.align
				));
				args.push(a);
				continue;
			}
			let t = self.param_t(&param.ty);
			params.push(format!("{name}: {t}"));
			match (&param.ty, c) {
				(Type::Closure(closure), Ty::Fn(..)) => {
					c_params.next().expect("a closure has its data");
					let (relay, trampoline) = self.closure(&param.ty, closure);
					args.push(format!("{relay}()"));
					if closure.kept {
						// Given to Rust, which frees it through `free`.
						c_params.next().expect("a kept closure has its free");
						gives.push(format!("const {a} = rt.give([{trampoline}, {name}]);"));
						args.push(a);
						args.push("rt.fn.free".to_string());
					} else {
						lines.push(format!("const {a} = rt.lend([{trampoline}, {name}]);"));
						args.push(a);
					}
				}
				(_, Ty::ForeignReader) => {
					let l = self.layout(&Ty::ForeignReader);
					lines.push(format!(
						"const {a} = rt.alloc({}, {});\nrt.readerOf({a}, {name});",
						l.size, l.align
					));
					args.push(a);
				}
				(Type::Callback(..), c) | (Type::Box(_), c @ Ty::Struct(_))
					if matches!(param.ty.base(), Type::Callback(..)) =>
				{
					let l = self.layout(c);
					let put = self.put(param.ty.base(), name, &a, Write::Argument);
					gives.push(format!("const {a} = rt.alloc({}, {});\n{put}", l.size, l.align));
					args.push(a);
				}
				(Type::Waker, _) => {
					let l = self.layout(&Ty::Waker);
					gives.push(format!(
						"const {a} = rt.alloc({}, {});\nrt.wakerOf({a}, {name});",
						l.size, l.align
					));
					args.push(a);
				}
				(Type::Future, _) => {
					let l = self.layout(&Ty::ForeignFuture);
					// Subscribing can run an overridden `then`, which can throw: do it before
					// reading handles and before any give, so a refused call transfers nothing.
					lines.push(format!("const f{k}$ = rt.futurePrepare({name});"));
					gives.push(format!(
						"const {a} = rt.alloc({}, {});\nrt.futurePut({a}, f{k}$);",
						l.size, l.align
					));
					args.push(a);
				}
				// A promise whose value, once Rust's poll is ready, the glue sets in its slot.
				(Type::ValueFuture(output), c) => {
					let l = self.layout(c);
					let set = self.slot_output(output);
					lines.push(format!("const fv{k}$ = rt.futurePrepare({name}, false, {set});"));
					gives.push(format!(
						"const {a} = rt.alloc({}, {});\nrt.futurePut({a}, fv{k}$);",
						l.size, l.align
					));
					args.push(a);
				}
				// A promise whose value or rejection, kept with its future, becomes the payload.
				(Type::PayloadFuture(_), _) => {
					let l = self.layout(&Ty::ForeignFuture);
					let f = format!("f{k}$");
					lines.push(format!("const fp{k}$ = rt.futurePrepare({name}, true);"));
					gives.push(format!(
						"const {f} = rt.alloc({}, {});\nrt.futurePut({f}, fp{k}$);",
						l.size, l.align
					));
					let of = Sig {
						name: abi.rt("payload_future_from"),
						params: vec![("future".to_string(), Ty::ForeignFuture)],
						ret: Ty::PayloadFuture,
					};
					let Ret::At(at) = self.invoke_at(&of, vec![f], &mut gives, &a) else {
						unreachable!("a payload future returns through a pointer")
					};
					// It runs among the gives, after the handles are read, so Node's addon
					// calls it at once, serving no JavaScript that could close one of them.
					if let Some(sig) = self.calls.get_mut(&of.name) {
						sig.direct = true;
					}
					args.push(at);
				}
				// Checked with the rest, then given: Rust drops the token, as it drops what
				// it owns or once a borrow's call returns. What Rust owns of a class that
				// closes closes as the module unloads while Rust holds it, as its drop
				// would; a borrow stays the caller's, open while the call pends or after.
				(ty, _) if let Type::Js(class) = ty.base() => {
					lines.push(format!("rt.jsCheck({name}, {:?});", class.name));
					gives.push(match class.close && !matches!(ty, Type::Ref(..)) {
						true => format!(
							"const {a} = rt.giveUnload({name}, () => ({name} as unknown as {{ close(): void }}).close());"
						),
						false => format!("const {a} = rt.give({name});"),
					});
					args.push(a);
				}
				(ty, c) => {
					let line = self.pass(ty, c, name, &a);
					match self.holding && matches!(c, Ty::Handle { .. }) {
						true => opens.push(line),
						false => lines.push(line),
					}
					args.push(a);
				}
			}
		}
		let outs: Vec<(String, Ty)> = c_params.filter(|(_, ty)| !abi::is_status(ty)).cloned().collect();
		lines.extend(opens);
		lines.extend(gives);
		if function
			.params
			.iter()
			.enumerate()
			.any(|(k, p)| twin_params.get(k).is_none_or(Option::is_none) && self.shares(&p.ty))
		{
			lines.push("rt.shareAll();".to_string());
		}
		self.holding = false;

		let ok = strip_refs(&function.ok);
		let payload = ok == Type::Payload;
		let err = function.err.as_ref().map(strip_refs);
		let ok_t = match &function.ok {
			Type::Tuple(elements) if twin_returns.iter().take(elements.len()).any(Option::is_some) => {
				let parts: Vec<String> = (elements.iter().enumerate())
					.map(|(n, e)| match twin_returns.get(n).and_then(|b| b.as_ref()) {
						Some(back) => self.back_t(back),
						None => self.type_at(&strip_refs(e), Position::Output),
					})
					.collect();
				format!("[{}]", parts.join(", "))
			}
			_ if let Some(back) = twin_returns.first().and_then(|b| b.as_ref()) => self.back_t(back),
			_ => self.returned_t(&ok),
		};
		let err_back = function
			.err
			.as_ref()
			.and_then(|_| twin_returns.last().and_then(|b| b.as_ref()));
		let value_t = match &err {
			Some(err) => {
				let err_t = match err_back {
					Some(back) => self.back_t(back),
					None => self.err_t(err, Position::Output),
				};
				format!("std.Result<{}, {err_t}>", self.value(&ok, &ok_t))
			}
			None => ok_t.clone(),
		};
		let ret_t;
		if let Some(abi::Future {
			handle,
			start,
			poll,
			free,
		}) = &export.future
		{
			ret_t = format!("std.Call<{value_t}>");
			// Its outputs, without the thread check a future that is not `Send` polls with.
			let poll_outs: Vec<(String, Ty)> = poll.params[2..]
				.iter()
				.filter(|(_, ty)| !abi::is_status(ty))
				.cloned()
				.collect();
			// The poll, which completes the future.
			let poll_name = format!("p_{}", self.bare(&c_name));
			let mut poll_lines = Vec::new();
			let mut poll_args = vec!["f".to_string(), "w$".to_string()];
			for (n, ty) in &poll_outs {
				poll_lines.push(out_decl(self, n, ty));
				poll_args.push(format!("o_{n}"));
			}
			let ready = match &ok {
				Type::Unit => "undefined".to_string(),
				_ => self.lift_outs(&function.ok, &ok, &[], &[]),
			};
			let ready = match &err {
				Some(_) => format!("std.Ok({ready})"),
				None => ready,
			};
			let failed = err
				.as_ref()
				.map(|err| format!("std.Err({})", self.error_get(err, "o_err")));
			let ret = self.invoke(poll, poll_args, &mut poll_lines);
			let Ret::Value(r) = ret else {
				unreachable!("a poll returns its state")
			};
			let mut cases = vec![format!("case 1:\n\treturn [true, {ready}];")];
			if let Some(failed) = &failed {
				cases.push(format!("case 2:\n\treturn [true, {failed}];"));
			}
			cases.push("default:\n\treturn [false, undefined as never];".to_string());
			poll_lines.push(format!("switch ({r}) {{\n{}\n}}", indent(&cases.join("\n"))));
			let module_ = std::mem::replace(&mut self.module, "glue".to_string());
			self.payload = "unknown";
			let value_g = match &err {
				Some(err) => {
					let err_t = self.err_t(err, Position::Output);
					let ok_t = self.returned_t(&ok);
					format!("std.Result<{}, {err_t}>", self.value(&ok, &ok_t))
				}
				None => self.returned_t(&ok),
			};
			self.payload = "T";
			self.module = module_;
			self.helpers.insert(
				poll_name.clone(),
				format!(
					"export function {poll_name}(f: number, w$: number): [boolean, {value_g}] {{\n{}\n}}\n\n",
					indent(&poll_lines.join("\n"))
				),
			);
			// The call and its first poll in one, which completes the call if ready, or else
			// leaves it the future to poll.
			for (n, ty) in &poll_outs {
				lines.push(out_decl(self, n, ty));
				args.push(format!("o_{n}"));
			}
			let word = self.layout(&Ty::Data).size;
			lines.push(format!("const of$ = rt.alloc({word}, {word});"));
			args.push("of$".to_string());
			let started = self.invoke(start, args, &mut lines);
			let free_params: Vec<Ty> = free.params.iter().map(|(_, ty)| ty.clone()).collect();
			self.called(&free.name, &free_params, &free.ret);
			self.frees.insert(free.name.clone());
			let owned = match self.node {
				true => self.slot_free(handle, free.name.clone()),
				false => 0,
			};
			let future = self.handle_at("of$", owned);
			let Ret::Value(r) = started else {
				unreachable!("a start returns its state")
			};
			// A payload's read throws what its promise rejected with, which the call rejects with,
			// and is `unknown` in the glue's poll, which the call casts to `T`.
			let cast = match payload {
				true => format!(" as {ret_t}"),
				false => String::new(),
			};
			let mut cases = vec![match payload {
				true => format!("case 1:\n\treturn rt.readyWith(() => {ready}){cast};"),
				false => format!("case 1:\n\treturn std.ready({ready});"),
			}];
			if let Some(failed) = &failed {
				cases.push(format!("case 2:\n\treturn std.ready({failed}){cast};"));
			}
			cases.push(format!(
				"default:\n\treturn rt.pending({future}, g.{poll_name}, \"{}\"){cast};",
				free.name
			));
			lines.push(format!("switch ({r}) {{\n{}\n}}", indent(&cases.join("\n"))));
		} else {
			ret_t = value_t;
			for (n, ty) in &outs {
				lines.push(out_decl(self, n, ty));
				args.push(format!("o_{n}"));
			}
			let call = Sig {
				name: call_name.clone(),
				..export.call.clone()
			};
			let ret = self.invoke(&call, args, &mut lines);
			lines.extend(writes.iter().cloned());
			let slot_keeps: Vec<Option<String>> = function
				.slots()
				.map(|(_, lenders, _)| {
					let mut kept: Vec<String> = Vec::new();
					for arg in lenders {
						match arg {
							rust2_ir::ir::Arg::Receiver => {
								if !kept.iter().any(|s| s == "self") {
									kept.push("self".to_string());
								}
							}
							rust2_ir::ir::Arg::Param(n) => {
								let pname = &names[*n];
								if !kept.iter().any(|s| s == pname) {
									kept.push(pname.clone());
								}
							}
							rust2_ir::ir::Arg::Static | rust2_ir::ir::Arg::Unpassed => {}
						}
					}
					match kept.len() {
						0 => None,
						1 => Some(kept.pop().unwrap()),
						_ => Some(format!("[{}]", kept.join(", "))),
					}
				})
				.collect();
			match &err {
				Some(err) => {
					let Ret::Value(r) = &ret else {
						unreachable!("a call that fails returns whether it did")
					};
					let value = match &ok {
						Type::Unit => "undefined".to_string(),
						_ => self.lift_outs(&function.ok, &ok, &twin_returns, &slot_keeps),
					};
					let err_keep = slot_keeps.last().and_then(|k| k.as_deref());
					let error = match err_back {
						Some(back) => self.back_get(back, "o_err", err_keep),
						None => self.error_get(err, "o_err"),
					};
					// Node's addon returns whether it did as a boolean.
					let ok = match self.node {
						true => r.to_string(),
						false => format!("{r} !== 0"),
					};
					lines.push(format!("return {ok} ? std.Ok({value}) : std.Err({error});"));
				}
				None if ok == Type::Unit => {}
				None if outs.len() > writes.len() => {
					let value = self.lift_outs(&function.ok, &ok, &twin_returns, &slot_keeps);
					lines.push(format!("return {value};"));
				}
				None => {
					let value = match twin_returns.first().and_then(|b| b.as_ref()) {
						Some(back) => {
							let Ret::At(p) = &ret else {
								unreachable!("a returned std_ref crosses through sret")
							};
							let keep = slot_keeps.first().and_then(|k| k.as_deref());
							self.back_get(back, p, keep)
						}
						None => match ok {
							Type::Waker => self.result(&Type::Waker, &ret),
							_ => self.result(&ok, &ret),
						},
					};
					lines.push(format!("return {value};"));
				}
			}
		}
		self.module = module;

		let mut text = doc::sections(&function.docs).body;
		if handed.is_some() {
			text.push_str(
				"\n\nRust changes a copy of this value, which it returns first, as the call left it: this one never changes.",
			);
		}
		for (param, name) in function.params.iter().zip(&names) {
			if let Type::Closure(closure) = &param.ty {
				text.push_str(&match closure.kept {
					true => format!("\n\nRust keeps `{name}` until it drops it."),
					false => format!("\n\nRust calls `{name}` only during the call."),
				});
				if closure.params.iter().any(|p| matches!(p.base(), Type::Object(_))) {
					text.push_str(&format!(
						"\nAn object it lends lives only for that call of `{name}`: keep none past it."
					));
				}
				if closure.err.is_some() {
					text.push_str("\nIt fails by returning an `Err`; anything it throws aborts.");
				}
			}
			if let Type::ValueFuture(output) = &param.ty {
				text.push_str(&match output.err {
					Some(_) => format!("\n\nTo fail, `{name}` resolves to an `Err`; a rejection aborts."),
					None => format!("\n\nA rejection of `{name}` aborts."),
				});
			}
		}
		if function.future {
			text.push_str("\n\nCancelling it cancels it in Rust, losing nothing.");
		}
		let ret_t = match ok {
			Type::Unit if err.is_none() && !function.future => "void".to_string(),
			_ => ret_t,
		};
		if local != member {
			self.out().renames.insert(local.clone(), member.clone());
		}
		let text = self.function_docs(function, text);
		let body = self.frame(&lines);
		// Node's one package serves each of its targets: a function only some have fails on
		// the others before it reaches Rust, as the library's target says.
		let body = match self.lacks(function.on, &c_name) {
			Some(check) => format!("\t{check}\n{body}"),
			None => body,
		};
		// Generic over what the inputs whose output it returns produce.
		let generic = match function.params.iter().any(|p| p.ty == Type::PayloadFuture(true)) {
			true => "<T>",
			false => "",
		};
		Some(format!(
			"{}export function {local}{generic}({}): {ret_t} {{\n{body}\n}}\n",
			docs(&text, function.deprecated.as_deref(), ""),
			params.join(", "),
		))
	}

	/// The value of a call's outs, which return `ok`, or each element of a tuple.
	fn lift_outs(&mut self, declared: &Type, ok: &Type, returns: &[Option<Back>], keeps: &[Option<String>]) -> String {
		match declared {
			Type::Tuple(elements) => {
				let lifted: Vec<String> = (elements.iter().enumerate())
					.map(|(n, e)| match returns.get(n).and_then(|b| b.as_ref()) {
						Some(back) => {
							self.back_get(back, &format!("o_out{n}"), keeps.get(n).and_then(|k| k.as_deref()))
						}
						None => self.get(&strip_refs(e), &format!("o_out{n}"), true),
					})
					.collect();
				format!("[{}]", lifted.join(", "))
			}
			_ => match returns.first().and_then(|b| b.as_ref()) {
				Some(back) => self.back_get(back, "o_out", keeps.first().and_then(|k| k.as_deref())),
				None => self.returned(ok, "o_out"),
			},
		}
	}
}

/// The declaration of the local the call writes the out `name` of C type `ty` to.
fn out_decl(g: &Gen<'_>, name: &str, ty: &Ty) -> String {
	let Ty::Out(inner) = ty else {
		unreachable!("an out parameter is a pointer")
	};
	let l = g.layout(inner);
	format!("const o_{name} = rt.alloc({}, {});", l.size.max(1), l.align)
}
