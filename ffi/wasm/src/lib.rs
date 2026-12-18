//! TypeScript over the C ABI of a `wasm32-wasip1` build, for the web: `web/`, ES modules a
//! bundler takes as they are, over the `.wasm` that `cargo build --target wasm32-wasip1
//! --features web` makes of the crate, with no tool run on it after.
//!
//! The binding's API is rust2-ts's: each type is a module of its own, `web/<Type>.ts`,
//! exporting the type by its name and its functions, each taking `self` first, so a caller
//! writes `import * as Counter from "./web/Counter.ts"` and `Counter.get(c)`. `web/index.ts`
//! holds the free functions, the constants, and `load`, which instantiates the module before
//! any call. A record is a plain object, an enum without data a union of its variants' names,
//! an enum a union of objects tagged by variant, an object a handle disposed by
//! `[Symbol.dispose]` or freed by the garbage collector, a trait an interface JavaScript
//! implements, a `Result` a `std.Result`, and an async function's value a promise that
//! cancels. Names are each item's C name without the prefix: a type's in Pascal case, and a
//! function's in camel case.
//!
//! Each call reads and writes linear memory at the layouts C's wasm32 ABI gives the C
//! header's structs, which `rust2-js` computes, and passes each by that ABI: a struct
//! of one scalar as the scalar, any other through a pointer to a copy, and one returned
//! through a pointer the caller passes first. What JavaScript implements, a trait, a closure,
//! a waker, a future, or a reader, is a C function the module imports from `rust2`, whose
//! data is a token the binding finds its value by. The runtime they share is
//! [`runtime/rt.ts`](../runtime/rt.ts), and the module's std imports only web APIs: its
//! clock is `performance.now`, its randomness `crypto.getRandomValues`, and its output the
//! console.
//!
//! Beside each module it writes the module's JavaScript and declarations, which
//! `rust2-js` makes, and a `package.json`, so `web/` is an npm package whose `load`
//! defaults to the `.wasm` beside it.

use rust2_c::abi::Abi;
use rust2_ir::Package;
use rust2_js::{Binding, GLUE, Mode, Output, emit};

#[cfg(test)]
mod test;

/// The TypeScript runtime shared with Node through its platform-specific regions.
pub const RUNTIME: &str = include_str!("../runtime/rt.ts");

/// The Rust runtime the crate's `web` feature builds.
pub const GLUE_RUNTIME: &str = include_str!("../runtime/web.rs");

/// kio's ambient clock in the module, which the crate's `web` feature builds where the
/// facade builds with kio.
pub const CLOCK_RUNTIME: &str = include_str!("../runtime/clock.rs");

/// The host modules a web module's crates import typed Web APIs from, which the binding
/// carries as `host.ts`, with only those the module reaches: see [`host`].
pub const HOST: &str = include_str!("../runtime/host.ts");

/// The target the binding serves: wasm32, against the std that imports its platform, which
/// the binding implements with web APIs.
pub const TARGET: &str = "wasm32-wasip1";

/// One host module of [`HOST`]: its name, as a crate's `wasm_import_module` names it, the
/// object of its functions, and its region's source.
struct Module {
	name: &'static str,
	object: &'static str,
	functions: Vec<&'static str>,
	source: &'static str,
}

/// [`HOST`] split at its first region, the code every module shares, and its regions.
fn host_modules() -> &'static (&'static str, Vec<Module>) {
	static MODULES: std::sync::OnceLock<(&'static str, Vec<Module>)> = std::sync::OnceLock::new();
	MODULES.get_or_init(|| parse_host(HOST))
}

/// `host`, a `host.ts`, split as [`host_modules`] splits [`HOST`].
fn parse_host(host: &'static str) -> (&'static str, Vec<Module>) {
	const OPEN: &str = "// #region host ";
	const IMPORTS: &str = "\nexport const imports: Record<string, Record<string, (...args: never[]) => unknown>> = {\n";
	let imports = &host[host.find(IMPORTS).expect("host.ts exports its imports") + IMPORTS.len()..];
	let imports = &imports[..imports.find("\n};\n").expect("host.ts closes its imports")];
	// Each module's name, quoted, and the identifier of its object.
	let objects: std::collections::HashMap<&str, &str> = (imports.lines())
		.map(|line| {
			let (name, object) = (line.trim().strip_suffix(','))
				.and_then(|entry| entry.split_once(": "))
				.unwrap_or_else(|| panic!("host.ts's imports name each module's object: {line}"));
			(name.trim_matches('"'), object)
		})
		.collect();
	let first = host.find(OPEN).expect("host.ts has a module");
	let mut rest = &host[first..];
	let mut modules = Vec::new();
	while let Some(at) = rest.find(OPEN) {
		let line = &rest[at..rest[at..].find('\n').expect("a region's line ends") + at];
		let name = &line[OPEN.len()..];
		// A JavaScript string's text as it is, and a Rust one's.
		assert!(
			name.chars().all(|c| c.is_ascii_alphanumeric() || "-_./@".contains(c)),
			"a host module's name is plain: {name}"
		);
		let close = format!("// #endregion host {name}\n");
		let end = rest.find(&close).expect("host.ts closes each region") + close.len();
		let source = &rest[at..end];
		// Its object, which host.ts's own `imports` names it by: a `const` of a literal at
		// the top level, whose methods at one tab are the module's functions.
		let object = *objects
			.get(name)
			.unwrap_or_else(|| panic!("host.ts's imports name the object of {name}"));
		let open = format!("\nconst {object} = {{\n");
		let decl = source.find(&open).expect("a host module declares its object") + 1;
		let body = &source[decl..];
		let body = &body[..body.find("\n};\n").expect("a host module closes its object")];
		let functions = (body.lines())
			.filter_map(|line| line.strip_prefix('\t'))
			.filter_map(|line| line.split_once('(').map(|(name, _)| name))
			.filter(|name| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
			.collect();
		modules.push(Module {
			name,
			object,
			functions,
			source,
		});
		rest = &rest[end..];
	}
	assert_eq!(objects.len(), modules.len(), "host.ts's imports name only its regions");
	(&host[..first], modules)
}

/// Each host module [`HOST`] implements, by name, with its functions' names, so the export
/// refuses an import of any other.
pub fn host_imports() -> std::collections::BTreeMap<&'static str, Vec<&'static str>> {
	(host_modules().1.iter())
		.map(|module| (module.name, module.functions.clone()))
		.collect()
}

/// What [`host`] writes beside the binding, which the walk decides after the rest.
pub const HOST_FILES: [&str; 3] = ["host.ts", "host.js", "host.d.ts"];

/// `host.ts`, `host.js`, and `host.d.ts` of the binding of a module that reaches the host
/// modules `reached`, each by name: the regions of [`HOST`] of those alone, so a module that
/// reaches none ships no host module's code.
pub fn host(reached: &std::collections::BTreeSet<String>) -> Result<Vec<(String, String)>, String> {
	let (prelude, modules) = host_modules();
	if let Some(unknown) = reached
		.iter()
		.find(|name| !modules.iter().any(|m| m.name == name.as_str()))
	{
		return Err(format!(
			"no host module {unknown}, which the walk accepts, is in host.ts: a bug in rust2-ffi"
		));
	}
	let header: String = (prelude.lines())
		.take_while(|line| line.starts_with("//"))
		.map(|line| format!("{line}\n"))
		.collect();
	let mut ts = format!(
		"// Generated by rust2-ffi from its host.ts: the host modules this module reaches. Do not edit.\n//\n{header}\n"
	);
	let kept: Vec<&Module> = modules.iter().filter(|m| reached.contains(m.name)).collect();
	// The imports every module's code shares, which a binding with none would leave unused.
	if !kept.is_empty() {
		ts.push_str(prelude[header.len()..].trim_start_matches('\n'));
	}
	for module in &kept {
		ts.push_str(module.source);
		ts.push('\n');
	}
	let entries: String = (kept.iter())
		.map(|m| format!("\t\"{}\": {},\n", m.name, m.object))
		.collect();
	ts.push_str(&format!(
		"/** What the module imports from each host module, by its name. */\nexport const imports: Record<string, Record<string, (...args: never[]) => unknown>> = {{\n{entries}}};\n"
	));
	let (js, dts) = rust2_js::javascript("host.ts", &ts)?;
	Ok(vec![
		("host.ts".to_string(), ts),
		("host.js".to_string(), js),
		("host.d.ts".to_string(), dts),
	])
}

/// The WASI functions the runtime implements with web APIs: each method of its `wasi`
/// object, so the export refuses what `load` would by the same list.
pub fn wasi() -> &'static [&'static str] {
	static WASI: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
	WASI.get_or_init(|| {
		let start = RUNTIME
			.find("\nconst wasi = {\n")
			.expect("rt.ts declares its WASI functions");
		let body = &RUNTIME[start..];
		let body = &body[..body.find("\n};\n").expect("rt.ts closes its WASI functions")];
		// A method at the object's own level: one tab, its name, then its parameters.
		(body.lines())
			.filter_map(|line| line.strip_prefix('\t'))
			.filter_map(|line| line.split_once('(').map(|(name, _)| name))
			.filter(|name| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
			.collect()
	})
}

/// The TypeScript for `abi`'s items on [`TARGET`], whose header's contract is `contract`,
/// or none if the API does not serve it. `kio` is the crate the glue names kio by, where the
/// facade builds with it, whose timers the module's own clock serves.
pub fn generate(abi: &Abi<'_>, facade: &Package, contract: u64, kio: Option<&str>) -> Result<Option<Output>, String> {
	let Some(web) = abi.api.targets.iter().position(|t| t == TARGET) else {
		return Ok(None);
	};
	let reduced = format!("{TARGET}@default");
	let runtimes: &[&str] = match kio {
		Some(_) => &[GLUE_RUNTIME, CLOCK_RUNTIME],
		None => &[GLUE_RUNTIME],
	};
	emit(
		abi,
		facade,
		contract,
		Binding {
			mask: abi
				.api
				.targets
				.iter()
				.enumerate()
				.filter(|(i, t)| *i == web || *t == &reduced)
				.fold(0, |mask, (i, _)| mask | 1 << i),
			runtime: RUNTIME.to_owned(),
			runtimes,
			mode: Mode::Web {
				target: TARGET,
				glue: &|space, rust| glue(space, rust, kio),
			},
		},
	)
	.map(Some)
}

fn glue(space: &str, rust: &str, kio: Option<&str>) -> String {
	// kio's ambient timers arm on the module's own clock, which each C function
	// enters, as its `export!` says, and JavaScript's timer calls back into.
	// What JavaScript calls through `_call` runs in the clock too: a waker's drop may
	// drop a future whose deadline it disarms.
	let call = match kio {
		Some(_) => "\tlet _clock = clock();\n",
		None => "",
	};
	let clock = match kio {
		Some(kio) => format!(
			"mod clock;\n\n\
					use ::{kio} as kio;\n\n\
					pub(crate) use clock::enter as clock;\n\n\
					/// JavaScript's timer, which the clock armed, fired.\n#[unsafe(no_mangle)]\npub extern \"C\" fn {space}_deadline() {{\n\tclock::fired()\n}}\n\n"
		),
		None => String::new(),
	};
	format!(
		"//! Generated by rust2-ffi: what web/index.ts calls that the C ABI lacks. Do not edit.\n\n\
				mod runtime;\n\n\
				#[allow(unused_imports, reason = \"the C ABI's structs\")]\n\
				use crate::*;\n\n\
				use std::ffi::c_void;\n\n\
				use crate::rt;\n\n\
				/// The glue contract, which `load` checks before any other call.\n#[unsafe(no_mangle)]\npub extern \"C\" fn {space}_contract() -> u64 {{\n\t0x{GLUE}\n}}\n\n\
				#[unsafe(no_mangle)]\npub extern \"C\" fn {space}_fns() -> *const runtime::Fns {{\n\t&runtime::FNS\n}}\n\n\
				#[unsafe(no_mangle)]\npub extern \"C\" fn {space}_alloc(len: usize, align: usize) -> *mut u8 {{\n\truntime::alloc(len, align)\n}}\n\n\
				#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {space}_free(ptr: *mut u8, len: usize, align: usize) {{\n\tunsafe {{ runtime::dealloc(ptr, len, align) }}\n}}\n\n\
				#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {space}_call(f: Option<unsafe extern \"C\" fn(*mut c_void)>, data: *mut c_void) {{\n{call}\tif let Some(f) = f {{\n\t\tunsafe {{ f(data) }}\n\t}}\n}}\n\n\
				#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {space}_abort(ptr: *const u8, len: usize) {{\n\tlet text = unsafe {{ std::slice::from_raw_parts(ptr, len) }};\n\trt::fail(\"web\", &String::from_utf8_lossy(text))\n}}\n\n{clock}{rust}"
	)
}
