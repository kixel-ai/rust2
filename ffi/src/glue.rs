//! The Rust side of the C ABI: a crate of `extern "C"` functions over the facade, with the runtime beside it and the header in `include/`.
//!
//! Each function lifts its C arguments to Rust values, calls the Rust item by its path,
//! and lowers the result. A value is copied in from the caller's memory, which Rust
//! never frees, and lowered into memory the caller frees. A handle is borrowed as the
//! receiver or parameter is, or moved out of when taken by value.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::fmt::Write;
use std::hash::Hasher;
use std::path::{Path, PathBuf};

use rust2_ir::StableHasher;

use crate::abi::{self, Abi, CFG, Export, Ty};
use crate::ir::{
	Access, Arg, Closure, Collection, Family, Function, FutureOutput, Held, Jni, Literal, Mutability, On, Opaque, Read,
	Receiver, Task, TaskKind, Traits, Type,
};
use rust2_ir::Cargo;

/// The manifest of `rust2-std`, the runtime the glue depends on, published to crates.io.
const RUNTIME: &str = include_str!("../std/Cargo.toml");

/// The `key` of `rust2-std`'s `[package]`: its `version`, `0.<ABI>.<patch>`, which the glue
/// depends on, so any release of the runtime's ABI at least as new; or its `rust-version`.
pub(crate) fn runtime(key: &str) -> String {
	let manifest: toml::Table = RUNTIME.parse().expect("rust2-std's manifest is TOML");
	let value = manifest["package"][key].as_str();
	value
		.expect("rust2-std's manifest names its version and rust-version")
		.to_string()
}

/// `rust2_std::ABI`, read from the runtime's source: what each binding checks its library's
/// `<prefix>_std_abi()` against as it loads.
pub(crate) const STD_ABI: u32 = std_abi(include_str!("../std/lib.rs"));

/// The version `ffi/release/std.json` holds of rust2-std's package for `lang`.
pub(crate) fn std_version(lang: &str) -> &'static str {
	let versions: std::collections::HashMap<&str, &str> =
		serde_json::from_str(include_str!("../release/std.json")).expect("std.json maps each language to its version");
	versions[lang]
}

/// The number `source` declares as `pub const ABI: u32`, failing the build without one.
const fn std_abi(source: &str) -> u32 {
	const NEEDLE: &[u8] = b"\npub const ABI: u32 = ";
	let source = source.as_bytes();
	let mut at = 0;
	'find: while at + NEEDLE.len() <= source.len() {
		let mut i = 0;
		while i < NEEDLE.len() {
			if source[at + i] != NEEDLE[i] {
				at += 1;
				continue 'find;
			}
			i += 1;
		}
		let (mut at, mut abi) = (at + NEEDLE.len(), 0u32);
		while source[at] != b';' {
			assert!(source[at].is_ascii_digit(), "rust2_std::ABI is a decimal literal");
			abi = abi * 10 + (source[at] - b'0') as u32;
			at += 1;
		}
		return abi;
	}
	panic!("the runtime declares no rust2_std::ABI");
}

/// The `cfg` the crate's build script sets, to [`proven`]'s value for the check's profile,
/// when it builds under that profile, as cargo tells a build script its own. A leaf is then
/// proven against the bodies the build compiles, once the panic strategy and debug
/// assertions the crate compiles with are the check's too.
const PROVEN: &str = "rust2_ffi_proven";

/// [`PROVEN`]'s value for a check's profile: what the crate's `PROVEN` needs its own `cfg`s
/// to match, the panic strategy, and whether debug assertions are on.
fn proven(profile: &crate::ir::Profile) -> String {
	match profile.debug_assertions {
		true => format!("{} debug_assertions", profile.panic),
		false => profile.panic.clone(),
	}
}

/// [`proven`]'s values over each target's check, sorted, each with the profile it names.
fn provens(api: &crate::ir::Api) -> Vec<(String, &crate::ir::Profile)> {
	let mut provens: Vec<(String, &crate::ir::Profile)> = api.profiles.values().map(|p| (proven(p), p)).collect();
	provens.sort_by(|a, b| a.0.cmp(&b.0));
	provens.dedup_by(|a, b| a.0 == b.0);
	provens
}

/// The crate's build script, which refuses to build for a target but `api`'s, on which an
/// item a target compiles would be missing, or one it leaves out left over, and tells the
/// crate which it builds for, as the `cfg` [`CFG`], and whether its profile is the check's,
/// as [`PROVEN`]. On Android, it aligns the library to 16 KB pages. On Apple systems, it
/// sets the install name a package gives the library. On macOS, a CPython extension leaves
/// Python's symbols for the interpreter that loads it to resolve.
fn build(api: &crate::ir::Api) -> String {
	let targets = &api.targets;
	let list: Vec<String> = targets.iter().map(|t| format!("{t:?}")).collect();
	let list = list.join(", ");
	let names = targets.join(", ");
	let profiles: Vec<String> = (api.profiles.iter())
		.filter_map(|(target, p)| {
			let cfgs: Vec<String> = (p.cfgs.iter())
				.map(|cfgs| {
					let cfgs: Vec<String> = cfgs
						.iter()
						.map(|(name, value)| format!("({name:?}, {value:?})"))
						.collect();
					format!("&[{}]", cfgs.join(", "))
				})
				.collect();
			let vars: Vec<String> = p
				.vars
				.iter()
				.map(|(var, value)| format!("({var:?}, {value:?})"))
				.collect();
			Some(format!(
				"\t\tChecked {{\n\t\t\ttarget: {target:?},\n\t\t\tprofile: {:?},\n\t\t\tdir: {:?},\n\t\t\t\
				opt_level: {:?},\n\t\t\tdebug_assertions: {},\n\t\t\tdebug: {:?},\n\t\t\tcfgs: &[{}],\n\t\t\t\
				vars: &[{}],\n\t\t\tproven: {:?},\n\t\t}},\n",
				p.root,
				p.dir.as_ref()?,
				p.opt_level,
				p.debug_assertions,
				p.debug.to_string(),
				cfgs.join(", "),
				vars.join(", "),
				proven(p)
			))
		})
		.collect();
	let mut vars: Vec<&String> = api.profiles.values().flat_map(|p| p.vars.keys()).collect();
	vars.sort();
	vars.dedup();
	let reruns: String = (vars.iter())
		.map(|var| format!("\tprintln!(\"cargo::rerun-if-env-changed={var}\");\n"))
		.collect();
	format!(
		"// Generated by rust2-ffi. Do not edit.\n\n\
		/// What a target's check proved its leaves under, as cargo tells a build script.\n\
		struct Checked {{\n\
		\ttarget: &'static str,\n\
		\tprofile: &'static str,\n\
		\tdir: &'static str,\n\
		\topt_level: &'static str,\n\
		\tdebug_assertions: bool,\n\
		\tdebug: &'static str,\n\
		\tcfgs: &'static [&'static [(&'static str, &'static str)]],\n\
		\tvars: &'static [(&'static str, Option<&'static str>)],\n\
		\tproven: &'static str,\n\
		}}\n\n\
		fn main() {{\n\
		\t// What it prints depends on this script alone, and on what cargo passes it, not on\n\
		\t// the other files beside it, such as the Python extension a build copies there.\n\
		\tprintln!(\"cargo::rerun-if-changed=build.rs\");\n\
		\tlet target = std::env::var(\"TARGET\").expect(\"cargo sets TARGET\");\n\
		\tprintln!(\"cargo::rustc-check-cfg=cfg({CFG}, values({}))\");\n\
		\tif ![{list}].contains(&target.as_str()) {{\n\
		\t\tpanic!(\"exported for {names}, not {{target}}: export again with --target {{target}}\");\n\
		\t}}\n\
		\tprintln!(\"cargo::rustc-cfg={CFG}=\\\"{{target}}\\\"\");\n\
		\t// The profile each target's check proved the leaves under, as cargo tells a build\n\
		\t// script: its `PROFILE`, the directory it builds in, which tells one profile from\n\
		\t// another of the same `PROFILE` and holds the `build` directory `OUT_DIR` is in, its\n\
		\t// `OPT_LEVEL`, `DEBUG`, and debug assertions, the target's `cfg`s `RUSTFLAGS` may\n\
		\t// change, and the `CARGO_PROFILE_*` variables that may override the profile of\n\
		\t// another crate. Under another, the library may run code the proof never saw, so it\n\
		\t// makes no leaf call.\n\
		{reruns}\
		\tprintln!(\"cargo::rustc-check-cfg=cfg({PROVEN}, values({}))\");\n\
		\tlet profile = std::env::var(\"PROFILE\").expect(\"cargo sets PROFILE\");\n\
		\tlet out = std::path::PathBuf::from(std::env::var_os(\"OUT_DIR\").expect(\"cargo sets OUT_DIR\"));\n\
		\tlet build = out.ancestors().find(|dir| dir.file_name().is_some_and(|name| name == \"build\"));\n\
		\tlet dir = build.and_then(|build| build.parent()?.file_name()?.to_str());\n\
		\tlet opt_level = std::env::var(\"OPT_LEVEL\").expect(\"cargo sets OPT_LEVEL\");\n\
		\tlet assertions = std::env::var_os(\"CARGO_CFG_DEBUG_ASSERTIONS\").is_some();\n\
		\tlet debug = std::env::var(\"DEBUG\").expect(\"cargo sets DEBUG\");\n\
		\t// As cargo sets them, less the crate's features, the debug assertions above, and\n\
		\t// `rust2_ffi_c_abi`, which only marks the glue's exports, never what the check proved.\n\
		\tlet mut cfgs: Vec<(String, String)> = (std::env::vars_os())\n\
		\t\t.map(|(name, value)| (name.to_string_lossy().into_owned(), value.to_string_lossy().into_owned()))\n\
		\t\t.filter_map(|(name, value)| Some((name.strip_prefix(\"CARGO_CFG_\")?.to_string(), value)))\n\
		\t\t.filter(|(name, _)| ![\"FEATURE\", \"DEBUG_ASSERTIONS\", \"RUST2_FFI_C_ABI\"].contains(&name.as_str()))\n\
		\t\t.collect();\n\
		\tcfgs.sort();\n\
		\tlet checked: &[Checked] = &[\n{}\t];\n\
		\tfor check in checked {{\n\
		\t\tlet same = check.target == target\n\
		\t\t\t&& check.profile == profile\n\
		\t\t\t&& Some(check.dir) == dir\n\
		\t\t\t&& check.opt_level == opt_level\n\
		\t\t\t&& check.debug_assertions == assertions\n\
		\t\t\t&& check.debug == debug\n\
		\t\t\t&& (check.cfgs.iter()).any(|checked| checked.iter().copied().eq(cfgs.iter().map(|(name, value)| (name.as_str(), value.as_str()))))\n\
		\t\t\t&& (check.vars.iter()).all(|&(var, value)| std::env::var_os(var).as_deref() == value.map(std::ffi::OsStr::new));\n\
		\t\tif same {{\n\
		\t\t\tprintln!(\"cargo::rustc-cfg={PROVEN}=\\\"{{}}\\\"\", check.proven);\n\
		\t\t}}\n\
		\t}}\n\
		\t// rustc leaves Android's page size to the NDK, whose r27 and older align to 4 KB, and\n\
		\t// Google Play rejects a 64-bit library that is not aligned to 16 KB.\n\
		\tif std::env::var(\"CARGO_CFG_TARGET_OS\").is_ok_and(|os| os == \"android\") {{\n\
		\t\tprintln!(\"cargo::rustc-link-arg-cdylib=-Wl,-z,max-page-size=16384\");\n\
		\t}}\n\
		\tif std::env::var(\"CARGO_CFG_TARGET_VENDOR\").is_ok_and(|vendor| vendor == \"apple\") {{\n\
		\t\t// The install name a package gives the library, rather than the path the linker\n\
		\t\t// wrote it to. Cargo passes a build script's link arguments after `RUSTFLAGS`, so it\n\
		\t\t// wins over any a caller's flags set, and as this crate's alone, it leaves every\n\
		\t\t// dependency shared between libraries of different names.\n\
		\t\tif let Some(name) = std::env::var_os(\"RUST2_FFI_INSTALL_NAME\") {{\n\
		\t\t\tlet name = name.into_string().expect(\"RUST2_FFI_INSTALL_NAME is UTF-8\");\n\
		\t\t\tprintln!(\"cargo::rustc-link-arg-cdylib=-Wl,-install_name,{{name}}\");\n\
		\t\t}}\n\
		\t}}\n\
		\tprintln!(\"cargo::rerun-if-env-changed=RUST2_FFI_INSTALL_NAME\");\n\
		\t// The C ABI's functions are exported unless every binding built is one that calls\n\
		\t// none of them by name, such as Kotlin's, Python's, and Node's, which the runtime\n\
		\t// reaches through its own entry points. The web and C call them, so they keep them.\n\
		\tprintln!(\"cargo::rustc-check-cfg=cfg(rust2_ffi_c_abi)\");\n\
		\tlet inward = cfg!(any(feature = \"kotlin\", feature = \"python\", feature = \"node\"));\n\
		\tif !inward || cfg!(any(feature = \"web\", feature = \"c\")) {{\n\
		\t\tprintln!(\"cargo::rustc-cfg=rust2_ffi_c_abi\");\n\
		\t}}\n\
		\t// pyo3 targets the ABI of the interpreter it finds, whatever the feature asks for, such\n\
		\t// as a free-threaded one's own, which would load nowhere else.\n\
		\t#[cfg(feature = \"python\")]\n\
		\t{{\n\
		\t\tlet abi = pyo3_build_config::get().target_abi();\n\
		\t\tlet got = abi.kind().to_string();\n\
		\t\tassert!(\n\
		\t\t\tgot == \"abi3\",\n\
		\t\t\t\"the Python extension builds on abi3, but pyo3 targets {{got}} for the CPython {{}} it found: set PYO3_PYTHON to a CPython with a GIL, or PYO3_NO_PYTHON=1 to build without one\",\n\
		\t\t\tabi.version(),\n\
		\t\t);\n\
		\t\tpyo3_build_config::add_extension_module_link_args();\n\
		\t}}\n\
		}}\n",
		list.replace('"', "\\\""),
		provens(api)
			.iter()
			.map(|(p, _)| format!("{p:?}"))
			.collect::<Vec<_>>()
			.join(", ")
			.replace('"', "\\\""),
		profiles.concat(),
	)
}

/// The name the crate depends on the facade by, its root suffixed: the facade may be named
/// `bytes` or `std`, or as the crate itself, which the crate names too.
fn dependency(krate: &str) -> String {
	format!("{krate}_export")
}

/// The name the crate depends on a crate the facade does not re-export by, apart from the
/// facade's even when they share a name. `bytes` is the crate's own too, which cargo refuses
/// to depend on twice under two names, so it keeps its own.
fn reached(krate: &str) -> String {
	match krate {
		"bytes" => krate.to_string(),
		_ => format!("{krate}_reached"),
	}
}

/// The name the crate depends on a foreign type's crate by, apart from the facade's even
/// when the facade shares that crate's name.
fn foreign(krate: &str) -> String {
	format!("{krate}_foreign")
}

/// The Rust path of a foreign type, by its own crate's path: std's as std names it, and
/// another crate's through the name the crate depends on it by.
fn foreign_path(path: &[String]) -> String {
	let krate = match path[0].as_str() {
		"std" => "std".to_string(),
		krate => foreign(krate),
	};
	format!("::{krate}") + &path[1..].iter().map(|s| format!("::{}", ident(s))).collect::<String>()
}

/// A Rust name as the glue writes it: a keyword raw, as socket2's `Socket::type` needs.
fn ident(name: &str) -> String {
	match abi::RUST_KEYWORDS.contains(&name) {
		true => format!("r#{name}"),
		false => name.to_string(),
	}
}

/// The Rust path of a collection, without its arguments.
fn collection(c: Collection) -> String {
	match c {
		Collection::Vec => "::std::vec::Vec".to_string(),
		Collection::Box => "::std::boxed::Box".to_string(),
		Collection::Slice => unreachable!("a slice is spelled `[T]`"),
		Collection::Array(_) => unreachable!("an array is spelled `[T; N]`"),
		Collection::Iter | Collection::IterRef => "::std::vec::IntoIter".to_string(),
		Collection::BTreeSet => "::std::collections::BTreeSet".to_string(),
		Collection::BTreeMap => "::std::collections::BTreeMap".to_string(),
		Collection::HashSet => "::std::collections::HashSet".to_string(),
		Collection::HashMap => "::std::collections::HashMap".to_string(),
		Collection::VecDeque => "::std::collections::VecDeque".to_string(),
		Collection::BinaryHeap => "::std::collections::BinaryHeap".to_string(),
		Collection::SmallVec(_) => "::smallvec::SmallVec".to_string(),
		Collection::JsonMap => format!("::{}::Map", foreign("serde_json")),
	}
}

/// The array of `N` items `items`, a `Vec` of them, whose length a binding checked where it
/// made it, so C's wrong one aborts.
fn array(n: usize, items: &str) -> String {
	format!("<[_; {n}]>::try_from({items}).unwrap_or_else(|_| rt::fail(w, \"an array's length is not {n}\"))")
}

/// The Rust type of a `Result` of `ok` and `err` as `rust` spells each.
fn result_type(ok: String, err: String) -> String {
	format!("::std::result::Result<{ok}, {err}>")
}

/// The Rust type of a C function taking its data, then `params`, and returning `ret`, of
/// the ABI `abi`.
fn fn_pointer(abi: &str, params: &[Ty], ret: &Ty) -> String {
	let params: Vec<String> = std::iter::once("*mut ::std::ffi::c_void".to_string())
		.chain(params.iter().map(rs))
		.collect();
	format!("unsafe extern \"{abi}\" fn({}) -> {}", params.join(", "), rs(ret))
}

const NO_MANGLE: &str = "#[unsafe(no_mangle)]\n";

/// The `cfg` of a C function only C calls, such as a `_ref` twin taking a `std_ref`: the
/// crate's `c` feature, which the C and C++ library builds with, compiles it, so no other
/// binding's library carries it.
const C_ONLY: &str = "#[cfg(feature = \"c\")]\n";

/// What [`unwinding`] writes for each [`NO_MANGLE`] of a C function: it is exported only under
/// `rust2_ffi_c_abi`, which the build script sets unless the build is for bindings that call none of
/// them, so LLVM drops the thunks and inlines each body into its one caller.
const C_EXPORT: &str = "#[cfg_attr(rust2_ffi_c_abi, unsafe(no_mangle))]\n";

/// The macro [`unwinding`] writes each `unsafe` C function through.
const EXPORT: &str = "/// A C function, which under `kotlin` calls its body as `C-unwind` by the first name, as the\n/// JNI glue calls it, so a Kotlin closure's failed check unwinds through it to the native\n/// method below: through this one, as C and every other binding call it, any unwinding\n/// aborts, as a panic does.\nmacro_rules! export {\n\t($unwind:ident $(#[$m:meta])* fn $name:ident($($p:ident: $t:ty),* $(,)?) $(-> $r:ty)? $body:block) => {\n\t\t#[cfg(not(feature = \"kotlin\"))]\n\t\t#[cfg_attr(rust2_ffi_c_abi, unsafe(no_mangle))]\n\t\t$(#[$m])*\n\t\tpub unsafe extern \"C\" fn $name($($p: $t),*) $(-> $r)? $body\n\n\t\t#[cfg(feature = \"kotlin\")]\n\t\t#[cfg_attr(rust2_ffi_c_abi, unsafe(no_mangle))]\n\t\tpub unsafe extern \"C\" fn $name($($p: $t),*) $(-> $r)? {\n\t\t\tunsafe { $unwind($($p),*) }\n\t\t}\n\n\t\t#[cfg(feature = \"kotlin\")]\n\t\t$(#[$m])*\n\t\tpub unsafe extern \"C-unwind\" fn $unwind($($p: $t),*) $(-> $r)? $body\n\t};\n}\n\n";

/// `lib`, the crate's code, with each C function exported under `rust2_ffi_c_abi` alone, each `unsafe` one written through [`EXPORT`]'s
/// macro, defined before the first, its body named in `space`, which no C name is or starts
/// with and a `_`.
fn unwinding(lib: &str, space: &str) -> String {
	const FN: &str = "pub unsafe extern \"C\" fn ";
	let mut out = String::with_capacity(lib.len() + EXPORT.len());
	let mut defined = false;
	let mut lines = lib.split_inclusive('\n').peekable();
	while let Some(line) = lines.next() {
		if line != NO_MANGLE {
			out.push_str(line);
			continue;
		}
		let mut attrs = Vec::new();
		while let Some(attr) = lines.next_if(|l| l.starts_with("#[")) {
			attrs.push(attr);
		}
		let Some(head) = lines.next_if(|l| l.starts_with(FN)) else {
			out.push_str(C_EXPORT);
			attrs.iter().for_each(|attr| out.push_str(attr));
			continue;
		};
		if !defined {
			out.push_str(EXPORT);
			defined = true;
		}
		let head = &head[FN.len()..];
		let name = &head[..head.find('(').expect("a C function's parameters")];
		out.push_str(&format!("export! {{\n{space}_{name}\n"));
		attrs.iter().for_each(|attr| out.push_str(attr));
		out.push_str("fn ");
		out.push_str(head);
		// The body, to the brace closing it, the first line holding only one.
		for body in lines.by_ref() {
			out.push_str(body);
			if body == "}\n" {
				break;
			}
		}
		out.push_str("}\n");
	}
	out
}

/// `exports.txt`: each C function the crate's `modules` define, a line each, sorted, its name
/// then the features any of which builds it, none for every build that exports the C ABI.
/// Each module is its glue, before [`unwinding`], with the features any of which builds the
/// module. The release builder keeps exactly these global in a static library.
fn exports(modules: &[(&str, &[&str])]) -> String {
	let mut found: std::collections::BTreeMap<&str, Option<std::collections::BTreeSet<&str>>> = Default::default();
	for (glue, features) in modules {
		let lines: Vec<&str> = glue.lines().collect();
		for (i, line) in lines.iter().enumerate() {
			// The attribute's whole line, as the glue writes it and [`unwinding`] reads it: an
			// API's own name may hold `no_mangle`.
			// The node glue's own functions, which `node::glue` leaves unexported, are no
			// attribute line here, so the list leaves them out.
			if *line != NO_MANGLE.trim_end() {
				// Indented, it would be a C function the list leaves out, which every static
				// library would rename.
				assert_ne!(
					line.trim(),
					NO_MANGLE.trim_end(),
					"a C function's attribute, unindented"
				);
				continue;
			}
			// Only C calls it if [`C_ONLY`] is among the attributes before this one.
			let c_only = (lines[..i].iter().rev())
				.take_while(|l| l.starts_with("#["))
				.any(|l| *l == C_ONLY.trim_end());
			let only: Vec<&str> = (features.iter().copied()).chain(c_only.then_some("c")).collect();
			let features = &only[..];
			let head = (lines[i + 1..].iter())
				.find(|l| !l.starts_with("#["))
				.expect("a C function after its attributes");
			let at = head.find(" fn ").expect("a C function");
			assert!(
				head.starts_with("pub ") && head[..at].contains(" extern \""),
				"a C function: {head}"
			);
			let name = &head[at + 4..head.find('(').expect("a C function's parameters")];
			match found.entry(name).or_insert_with(|| Some(Default::default())) {
				entry if features.is_empty() => *entry = None,
				Some(set) => set.extend(features.iter().copied()),
				None => {}
			}
		}
	}
	let mut out = String::from(
		"# Generated by rust2-ffi: each C function the crate exports, then the features any of which\n# builds it, none for every build that exports the C ABI, which `kotlin`, `python`, and\n# `node` alone do not; `web` builds only for wasm32, and `c` what only C calls.\n",
	);
	for (name, features) in found {
		out.push_str(name);
		for feature in features.into_iter().flatten() {
			out.push(' ');
			out.push_str(feature);
		}
		out.push('\n');
	}
	out
}

/// `let result = call;`, which under `kotlin`, if a closure's failed check unwinds out of it,
/// first runs `after`, which ends what the call moved and writes back what it changed, so the
/// Kotlin caller sees both, as a Rust caller catching the panic would.
fn unwound(call: &str, after: &str) -> String {
	match after.is_empty() {
		true => format!("let result = {call};"),
		false => format!(
			"#[cfg(feature = \"kotlin\")]\n\tlet unwinding = rt::Unwinding::new(move || {{{}\n\t}});\n\tlet result = {call};\n\t#[cfg(feature = \"kotlin\")]\n\tunwinding.returned();",
			after.replace("\n\t", "\n\t\t")
		),
	}
}

/// Why the glue calls a function C implements as `C-unwind`.
const UNWINDING: &str = "// The same calling convention as C's, through which a Kotlin closure's failed check\n\t\t// unwinds back to the native method below.";

/// The Rust spelling of a C type.
pub(crate) fn rs(ty: &Ty) -> String {
	match ty {
		Ty::Void => "()".to_string(),
		Ty::Bool => "bool".to_string(),
		Ty::Int(int) => int.rust().to_string(),
		Ty::F32 => "f32".to_string(),
		Ty::F64 => "f64".to_string(),
		Ty::Char => "u32".to_string(),
		Ty::Buf => "rt::Buf".to_string(),
		Ty::U128 => "rt::U128".to_string(),
		Ty::Duration => "rt::Duration".to_string(),
		Ty::SocketAddr(Family::Any) => "rt::SocketAddr".to_string(),
		Ty::SocketAddr(Family::V4) => "rt::SocketAddrV4".to_string(),
		Ty::SocketAddr(Family::V6) => "rt::SocketAddrV6".to_string(),
		Ty::IpAddr(Family::Any) => "rt::IpAddr".to_string(),
		Ty::IpAddr(Family::V4) => "rt::Ipv4Addr".to_string(),
		Ty::IpAddr(Family::V6) => "rt::Ipv6Addr".to_string(),
		Ty::Struct(name) => name.clone(),
		// A C enum is an `int`.
		Ty::Enum(_) | Ty::Poll | Ty::Status => "i32".to_string(),
		Ty::Handle { .. } => "*const ::std::ffi::c_void".to_string(),
		Ty::Future(_) => "*mut rt::Future".to_string(),
		Ty::Waker => "rt::Waker".to_string(),
		Ty::Ref => "rt::Ref".to_string(),
		Ty::StrRef => "rt::StrRef".to_string(),
		Ty::ForeignFuture => "rt::ForeignFuture".to_string(),
		Ty::PayloadFuture => "PayloadFuture".to_string(),
		Ty::Payload => "Payload".to_string(),
		Ty::ValueFuture(name) => name.clone(),
		Ty::Slot(name) => format!("*mut {name}"),
		Ty::ForeignReader => "rt::ForeignReader".to_string(),
		Ty::Out(inner) => format!("*mut {}", rs(inner)),
		Ty::In(inner) => format!("*const {}", rs(inner)),
		Ty::InOut(inner) => format!("*mut {}", rs(inner)),
		Ty::Jni(_) => "*mut ::std::ffi::c_void".to_string(),
		Ty::Fn(params, ret) => format!("Option<{}>", fn_pointer("C", params, ret)),
		Ty::Data => "*mut ::std::ffi::c_void".to_string(),
	}
}

/// The crate that builds the C ABI.
pub(crate) struct Crate<'a> {
	pub(crate) abi: &'a Abi<'a>,
	/// The facade, a dependency of the crate, and how the check resolved it: the `[patch]`
	/// table the crate's own workspace resolves the exports with, and the dependency on each
	/// crate the facade builds with, as this host resolves it, which a staged API's crates
	/// are named by too.
	pub(crate) cargo: &'a Cargo,
	/// The Go module the export's packages are in, as [`go_module`] finds it.
	pub(crate) go: &'a GoModule,
}

/// Generated files and the names checked before any file is written.
pub(crate) struct Output {
	pub(crate) names: crate::lock::Names,
	files: Vec<(PathBuf, String)>,
	owned: Owned,
}

/// The directories an export owns, where an earlier export may have written files for
/// crates or packages this one has not.
pub(crate) struct Owned {
	stale: Vec<PathBuf>,
	/// Paths inside those that the export never writes and leaves as they are: Node's addon,
	/// which the consumer stages beside its package.
	spared: Vec<PathBuf>,
	/// Files an earlier rust2-ffi wrote that the export no longer does, each as the export's
	/// directory and its path there, removed by name, and their directory once that leaves it
	/// empty.
	obsolete: Vec<(PathBuf, PathBuf)>,
}

/// How the manifest of the runtime crate an export kept in `std/` began.
const LEGACY_STD: &str = "# Generated by rust2-ffi: rust2-std, the runtime the glue of ";

impl Owned {
	/// Those of the export into `out` of the library whose C prefix is `prefix`.
	pub(crate) fn of(out: &Path, prefix: &str) -> Self {
		// A link to a generated manifest proves nothing of the files beside it.
		let manifest = out.join("std/Cargo.toml");
		let legacy = std::fs::symlink_metadata(&manifest).is_ok_and(|meta| meta.is_file())
			&& std::fs::read_to_string(&manifest).is_ok_and(|manifest| manifest.starts_with(LEGACY_STD));
		let mut stale = vec![
			out.join("include").join(prefix),
			// rust2-std's headers and module map: a file another rust2-ffi wrote there and this
			// one does not, such as a module map, would still define a clang module.
			out.join("include").join("rust2"),
			out.join("go"),
			out.join("web"),
			out.join("src").join("web"),
			out.join("node"),
			out.join("src").join("node"),
		];
		// A family prefixed `rust2` keeps its own headers in the same directory.
		stale.dedup();
		Self {
			stale,
			spared: vec![out.join("node").join(format!("{prefix}.node"))],
			// The runtime an export kept in its own crate, in `src/rt/` and then in `std/`,
			// before it depended on the published `rust2-std`, which a Python source
			// distribution would still ship. `std/` only while its manifest is still the one
			// rust2-ffi wrote, since a consumer may put their own crate there since. And the
			// `FastNative` a Kotlin export wrote beside its binding before it moved into the
			// rust2.std package's directory, which would define it twice in a build of `kotlin/`.
			obsolete: [
				"kotlin/FastNative.kt",
				"src/rt.rs",
				"src/rt/android.rs",
				"src/rt/borrow.rs",
				"src/rt/thread.rs",
				"src/rt/future.rs",
				"src/dart/runtime.rs",
			]
			.into_iter()
			.chain(
				[
					"std/src/lib.rs",
					"std/src/android.rs",
					"std/src/borrow.rs",
					"std/src/thread.rs",
					"std/src/future.rs",
					"std/src/dart.rs",
					"std/src/node.rs",
					"std/Cargo.toml",
				]
				.into_iter()
				.filter(|_| legacy),
			)
			.map(PathBuf::from)
			// Each part past the first of a split Kotlin binding, `<prefix>_<n>.kt` from 2 on,
			// which a build of `kotlin/` would compile again beside an export of fewer. Only
			// one the exporter wrote goes, by its header, never a file of the app's own.
			.chain(
				(std::fs::read_dir(out.join("kotlin")).into_iter().flatten().flatten()).filter_map(|entry| {
					let name = entry.file_name().into_string().ok()?;
					let n = name.strip_prefix(prefix)?.strip_prefix('_')?.strip_suffix(".kt")?;
					let part = n.bytes().all(|b| b.is_ascii_digit()) && !n.starts_with('0');
					let part = part && n.parse::<usize>().is_ok_and(|n| n >= 2);
					let written = || {
						let head = crate::kotlin::HEAD.as_bytes();
						let mut start = vec![0; head.len()];
						let read = std::fs::File::open(entry.path())
							.and_then(|mut f| std::io::Read::read_exact(&mut f, &mut start));
						read.is_ok() && start == head
					};
					(part && written()).then(|| PathBuf::from("kotlin").join(&name))
				}),
			)
			.map(|file| (out.to_path_buf(), file))
			.collect(),
		}
	}

	/// Whether a directory holding one of `files` within these is a link, which
	/// [`prune`](Self::prune) removes rather than follows, so only an export that writes the
	/// files again leaves them in place.
	pub(crate) fn linked(&self, files: &[PathBuf]) -> bool {
		let mut seen = HashSet::new();
		let owned = |dir: &Path| self.stale.iter().any(|stale| dir.starts_with(stale));
		files.iter().any(|file| {
			// A directory seen already was checked with each above it.
			(file.ancestors().skip(1))
				.take_while(|dir| owned(dir) && seen.insert(*dir))
				.any(|dir| std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_symlink()))
		})
	}

	/// Remove from each directory what is not one of `files` or spared, and each obsolete file.
	pub(crate) fn prune(&self, files: &HashSet<&Path>) -> Result<(), String> {
		for dir in &self.stale {
			match std::fs::symlink_metadata(dir) {
				// A link, as the export never writes, goes itself: pruning would follow it.
				Ok(meta) if meta.is_symlink() => {
					std::fs::remove_file(dir).map_err(|err| format!("removing {}: {err}", dir.display()))?
				}
				Ok(_) => prune(dir, files, &self.spared)?,
				Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
				Err(err) => return Err(format!("reading {}: {err}", dir.display())),
			}
		}
		for (root, relative) in &self.obsolete {
			// Only a file the export itself wrote: none through a link the consumer made, which
			// may lead out of the export, as to a directory other code shares.
			let mut path = root.clone();
			let mut skip = false;
			for component in relative.components() {
				path.push(component);
				match std::fs::symlink_metadata(&path) {
					Ok(meta) if !meta.is_symlink() => continue,
					Ok(_) => skip = true,
					Err(err) if err.kind() == std::io::ErrorKind::NotFound => skip = true,
					Err(err) => return Err(format!("reading {}: {err}", path.display())),
				}
				break;
			}
			if skip || files.contains(path.as_path()) {
				continue;
			}
			std::fs::remove_file(&path).map_err(|err| format!("removing {}: {err}", path.display()))?;
			// Its directory, if that leaves it empty, as `src/rt/` does.
			let _ = path.parent().map(std::fs::remove_dir);
		}
		Ok(())
	}
}

impl Output {
	fn file(&mut self, path: &Path, text: &str) {
		self.files.push((path.to_path_buf(), text.to_string()));
	}

	/// Each file the export writes, with its content.
	pub(crate) fn files(&self) -> impl Iterator<Item = (&Path, &str)> {
		self.files.iter().map(|(path, text)| (path.as_path(), text.as_str()))
	}

	/// Refuse a baseline below a directory the export owns, which removes what it did not write.
	pub(crate) fn check_baseline(&self, baseline: &Path) -> Result<(), String> {
		let baseline =
			std::fs::canonicalize(baseline).map_err(|err| format!("reading {}: {err}", baseline.display()))?;
		for dir in &self.owned.stale {
			if baseline.starts_with(resolve(dir)?) {
				return Err(format!(
					"--baseline {} lies inside {} which the export replaces: commit the baseline outside --out",
					baseline.display(),
					dir.display()
				));
			}
		}
		Ok(())
	}

	/// Write a validated export, removing the C++ headers and Go files an earlier one wrote
	/// that this one does not. A file whose content is unchanged keeps its mtime, so a build
	/// of the export that cargo or a consumer fingerprints stays fresh.
	pub(crate) fn write(self) -> Result<crate::lock::Names, String> {
		let files: HashSet<&Path> = self.files.iter().map(|(path, _)| path.as_path()).collect();
		self.owned.prune(&files)?;
		for (path, text) in &self.files {
			rust2_ir::write(path, text)?;
		}
		Ok(self.names)
	}
}

/// Remove what `dir` holds that is not one of `keep`, and each directory that leaves empty.
fn prune(dir: &Path, keep: &HashSet<&Path>, spared: &[PathBuf]) -> Result<(), String> {
	let entries = std::fs::read_dir(dir).map_err(|err| format!("reading {}: {err}", dir.display()))?;
	for entry in entries {
		let entry = entry.map_err(|err| format!("reading {}: {err}", dir.display()))?;
		let path = entry.path();
		let kind = entry
			.file_type()
			.map_err(|err| format!("reading {}: {err}", path.display()))?;
		if kind.is_dir() {
			if !spared.contains(&path) {
				prune(&path, keep, spared)?;
			}
		} else if !keep.contains(path.as_path()) && !spared.contains(&path) {
			std::fs::remove_file(&path).map_err(|err| format!("removing {}: {err}", path.display()))?;
		}
	}
	let empty = std::fs::read_dir(dir)
		.map_err(|err| format!("reading {}: {err}", dir.display()))?
		.next()
		.is_none();
	if empty {
		std::fs::remove_dir(dir).map_err(|err| format!("removing {}: {err}", dir.display()))?;
	}
	Ok(())
}

impl Crate<'_> {
	/// The facade's package name.
	fn packages(&self) -> String {
		self.cargo.facade.name.clone()
	}

	/// Write the crate into `out`: `Cargo.toml`, `src/`, `include/<prefix>.h`, `.hpp`, and a
	/// `.hpp` per crate in `include/<prefix>/`,
	/// `kotlin/<prefix>.kt`, whose JNI functions the crate's `kotlin` feature builds,
	/// `python/<prefix>.py`, whose CPython extension its `python` feature builds,
	/// `swift/<prefix>.swift` with the clang module it imports the header through, and
	/// `go/<prefix>.go`.
	pub(crate) fn generate(&self, out: &Path) -> Result<Output, String> {
		// Cargo unifies in what the facade enables in its dependencies.
		let facade = &self.cargo.facade;
		let paths = Paths::of(out)?;
		let mut features: Vec<String> = facade.features.iter().map(|f| format!("{f:?}")).collect();
		features.sort();
		let dependencies = format!(
			"{} = {{ package = {:?}, path = {:?}, default-features = false, features = [{}] }}\n",
			dependency(&facade.lib),
			facade.name,
			paths.to(&facade.dir)?,
			features.join(", ")
		);
		// A foreign type, exported as an object when no export is its crate, resolves to the
		// version the exports build with, as `bytes` does: one per major version per
		// resolution. Its features are the ones the exports enable, so the glue adds none.
		let api = self.abi.api;
		let foreign: String = [
			("url", "url", "2"),
			("serde_json", "serde_json", "1"),
			("tracing_core", "tracing-core", "0.1"),
		]
		.into_iter()
		.filter(|(krate, ..)| {
			(api.objects.iter()).any(|o| o.foreign && o.path[0] == *krate)
				|| (api.enums.iter()).any(|e| e.foreign && e.path[0] == *krate)
		})
		.map(|(krate, package, version)| {
			format!(
				"{} = {{ package = \"{package}\", version = \"{version}\", default-features = false }}\n",
				foreign(krate)
			)
		})
		.collect();
		// A crate the facade does not re-export, whose types an export names, as the facade
		// resolves it, so they are the facade's types.
		// One only some targets' APIs name builds on those alone, as the facade's does.
		let mut every = String::new();
		let mut targeted: std::collections::BTreeMap<&str, String> = Default::default();
		// jni, on the targets of the functions that take its values, which the glue names
		// through it. It routes no facade path, since a facade item may be named `jni`.
		let methods = (api.records.iter().flat_map(|r| &r.methods))
			.chain(api.enums.iter().flat_map(|e| &e.methods))
			.chain(api.objects.iter().flat_map(|o| &o.methods));
		let on = (api.functions.iter().chain(methods))
			.filter(|f| f.jni())
			.fold(0, |on, f| on | f.on.0);
		let jni = (on != 0).then(|| crate::ir::Reached {
			krate: "jni".to_string(),
			targets: (api.targets.iter().enumerate())
				.filter(|(i, _)| on >> i & 1 == 1)
				.map(|(_, t)| t.clone())
				.collect(),
		});
		for r in api.reached.iter().chain(&jni) {
			let Some(keys) = self.cargo.crates.get(&r.krate) else {
				return Err(format!(
					"the facade builds with no crate `{}` here, which the API names",
					r.krate
				));
			};
			// The crate's own `bytes` keeps the default features the glue builds it with.
			let line = format!(
				"{} = {}\n",
				reached(&r.krate),
				paths.dependency(keys, r.krate != "bytes")?
			);
			// The glue's own `Bytes` is the facade's, on every target: cargo refuses one name
			// from two sources, and a `path` or `git` source has one for all targets.
			match r.targets == api.targets || r.krate == "bytes" {
				true => every.push_str(&line),
				false => (r.targets.iter()).for_each(|t| targeted.entry(t).or_default().push_str(&line)),
			}
		}
		let targeted: String = (targeted.into_iter())
			.map(|(target, lines)| format!("[target.{target:?}.dependencies]\n{lines}\n"))
			.collect();
		// The crate's own `bytes`, unless the facade's stands for it. Its floor is the runtime's.
		let own = match api.reached.iter().any(|r| r.krate == "bytes") {
			true => "",
			false => "bytes = \"1\"\n",
		};
		let dependencies = format!("{dependencies}{foreign}{every}{own}");
		// The facade's oldest toolchain is the crate's, which cargo sets as rustc compiles it,
		// though no older than its runtime needs; cargo checks the value's form.
		let rust_version = match self.cargo.rust_version.as_deref() {
			Some(version) if !version.is_empty() => {
				let parts =
					|version: &str| -> Vec<u64> { version.split('.').map(|p| p.parse().unwrap_or(0)).collect() };
				let floor = runtime("rust-version");
				let version = match parts(version) < parts(&floor) {
					true => floor.as_str(),
					false => version,
				};
				format!("rust-version = {version:?}\n")
			}
			_ => String::new(),
		};
		// A facade's own `bytes` from a path or git is the runtime's too: rust2-std's, from
		// crates.io, patched to it, so a buffer the runtime makes holds the facade's `Bytes`.
		let bytes = (api.reached.iter().any(|r| r.krate == "bytes")).then(|| self.cargo.crates["bytes"].as_str());
		let (patch, exact) = paths.patch(&self.cargo.patch, bytes)?;
		// Under `RUST2_STD`, which patches it in, exactly the checkout's runtime, which a newer
		// release on crates.io would otherwise outrank.
		let requirement = format!("{}{}", if exact { "=" } else { "" }, runtime("version"));
		let manifest = |version: &str| {
			format!(
				"# Generated by rust2-ffi: the C ABI of the pub API of {packages}.\n\
			[package]\n\
			name = \"{package}-ffi\"\n\
			version = \"{version}\"\n\
			edition = \"2024\"\n\
			{rust_version}\
			publish = false\n\
			\n\
			[lib]\n\
			name = \"{lib}\"\n\
			crate-type = [\"staticlib\", \"cdylib\"]\n\
			\n\
			[dependencies]\n\
			{dependencies}\
			rust2-std = \"{runtime}\"\n\
			jni-sys = {{ version = \"0.4\", optional = true }}\n\
			pyo3-ffi = {{ version = \"0.30\", optional = true, features = [\"extension-module\"] }}\n\
			smallvec = {{ version = \"1.16\"{smallvec_optional} }}\n\
			\n\
			[build-dependencies]\n\
			pyo3-build-config = {{ version = \"0.30\", optional = true }}\n\
			\n\
			[features]\n\
			# The JNI functions kotlin/{lib}.kt calls. Alone, it exports no C function of the header.\n\
			kotlin = [\"dep:jni-sys\"]\n\
			# The CPython extension python/{lib}.py loads, on the stable ABI: every CPython from 3.11\n\
			# with a GIL loads it. Alone, it exports no C function of the header.\n\
			python = [\"dep:pyo3-ffi\", \"pyo3-ffi/abi3-py311\", \"dep:pyo3-build-config\"{smallvec_feature}]\n\
			# What web/index.ts calls that the C ABI lacks, built for wasm32-wasip1.\n\
			web = [\"rust2-std/web\"]\n\
			# The Node-API addon node/index.ts loads, as node/{lib}.node. Alone, it exports no C function of\n\
			# the header.\n\
			node = [\"rust2-std/node\"]\n\
			# The C functions only C calls, such as each `_ref` twin taking a `std_ref`, which the C and C++\n\
			# library builds with and every other binding's leaves out.\n\
			c = []\n\
			\n\
			{targeted}\
			[workspace]\n\
			{patch}",
				package = facade.name,
				packages = self.packages(),
				// Python's extension uses smallvec, which an API taking a `SmallVec` needs always.
				smallvec_optional = if self.abi.small_vec { "" } else { ", optional = true" },
				smallvec_feature = if self.abi.small_vec { "" } else { ", \"dep:smallvec\"" },
				lib = self.abi.prefix,
				runtime = requirement,
			)
		};
		// Only Kotlin passes a JNI value, so every other language exports the rest.
		let rest = self.abi.api.without_jni();
		let rest = self.abi.without_jni(&rest);
		let (header, contract, c) = crate::c::header(&rest, &self.packages());
		let GoModule { module, go_mod } = self.go;
		let rest = &rest;
		// Each language's binding reads only the ABI, so they are generated at once, each on
		// a thread of its own; the first error in this order fails the export.
		let packages = self.packages();
		let (packages, facade) = (&packages, &self.cargo.facade);
		let (cpp, kotlin, python, swift, go, web, node) = std::thread::scope(|s| {
			let cpp = s.spawn(|| crate::cpp::headers(rest, packages));
			let kotlin = s.spawn(|| crate::kotlin::generate(self.abi, packages, contract));
			let python = s.spawn(|| crate::python::generate(rest, packages, contract));
			let swift = s.spawn(|| crate::swift::generate(rest, packages, contract));
			let go = s.spawn(|| crate::go::generate(rest, packages, contract, module));
			let web = s.spawn(|| crate::web::generate(rest, facade, contract));
			let node = s.spawn(|| crate::web::node(rest, facade, contract));
			Ok::<_, String>((
				join(cpp)?,
				join(kotlin)?,
				join(python)?,
				join(swift)?,
				join(go)?,
				join(web)?,
				join(node)?,
			))
		})?;
		let mut names: std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>> = [
			("C", c),
			("C++", cpp.names),
			("Kotlin", kotlin.names),
			("Python", python.names),
			("Swift", swift.names),
			("Go", go.names),
		]
		.into_iter()
		.map(|(language, names)| (language.to_string(), names))
		.collect();
		if let Some(web) = &web {
			names.insert("TypeScript".to_string(), web.names.clone());
		}
		if let Some(node) = &node {
			names.insert("Node".to_string(), node.names.clone());
		}
		let mut output = Output {
			names,
			files: Vec::new(),
			owned: Owned::of(out, &self.abi.prefix),
		};
		let mut generator = Gen {
			abi: self.abi,
			packages: self.packages(),
			contract,
			dependency: dependency(&facade.lib),
			lends: false,
			holding: Cell::new(false),
			holder: RefCell::new(None),
			on: On::ALL,
			out: String::new(),
			checking: Cell::new(false),
			reserved: Cell::new(false),
			web: web.is_some(),
			node: node.is_some(),
			variants: String::new(),
			unwind: self.abi.space("unwind"),
			c_only: false,
		};
		generator.lib();
		let mut modules: Vec<(&str, &[&str])> = vec![
			(&generator.out, &[]),
			(&kotlin.glue, &["kotlin"]),
			(&python.glue, &["python"]),
		];
		modules.extend(web.as_ref().map(|web| (web.glue.as_str(), &["web"][..])));
		modules.extend(node.as_ref().map(|node| (node.glue.as_str(), &["node"][..])));
		output.file(&out.join("exports.txt"), &exports(&modules));
		output.file(&out.join("Cargo.toml"), &manifest("0.0.0"));
		output.file(&out.join("src/lib.rs"), &unwinding(&generator.out, &generator.unwind));
		output.file(&out.join("build.rs"), &build(self.abi.api));
		output.file(&out.join("include").join(format!("{}.h", self.abi.prefix)), &header);
		// rust2-std's headers, which the C and C++ packages depend on, and every other
		// package the C header reaches carries beside it.
		output.file(&out.join("include/rust2/std.h"), crate::c::STD_H);
		output.file(&out.join("include/rust2/std.hpp"), crate::cpp::RUNTIME);
		// std.h's clang module, through which the export's Swift shares rust2-std's types.
		output.file(&out.join("include/rust2/module.modulemap"), crate::swift::STD_MODULEMAP);
		for (path, header) in &cpp.files {
			output.file(&out.join("include").join(path), header);
		}
		output.file(&out.join("src/jni/mod.rs"), &kotlin.glue);
		output.file(&out.join("src/jni/rt.rs"), crate::kotlin::GLUE_RUNTIME);
		for (name, source) in &kotlin.kotlin {
			output.file(&out.join("kotlin").join(name), source);
		}
		output.file(
			&out.join("kotlin").join(format!("{}.pro", self.abi.prefix)),
			&kotlin.rules,
		);
		// The rust2.std package's sources, which the Kotlin imports, for rust2's tests and a
		// build from source; the Maven package requires the published one.
		for (path, source) in crate::kotlin::STD {
			output.file(&out.join("kotlin").join(path), source);
		}
		output.file(&out.join("src/python/mod.rs"), &python.glue);
		output.file(&out.join("src/python/rt.rs"), crate::python::GLUE_RUNTIME);
		output.file(&out.join("python/rust2_std/__init__.py"), crate::python::STD);
		output.file(&out.join("python/rust2_std/py.typed"), "");
		output.file(
			&out.join("python").join(format!("{}.py", self.abi.prefix)),
			&python.python,
		);
		if let Some(web) = web {
			output.file(&out.join("src/web/mod.rs"), &web.glue);
			output.file(&out.join("src/web/runtime.rs"), crate::web::GLUE_RUNTIME);
			for (path, text) in &web.files {
				output.file(&out.join("web").join(path), text);
			}
		}
		if let Some(node) = node {
			output.file(&out.join("src/node/mod.rs"), &node.glue);
			for (path, text) in &node.files {
				output.file(&out.join("node").join(path), text);
			}
		}
		let swift_dir = out.join("swift");
		output.file(&swift_dir.join(format!("{}.swift", self.abi.prefix)), &swift.swift);
		output.file(&swift_dir.join("module.modulemap"), &swift.modulemap);
		output.file(
			&swift_dir.join(format!("{}_atomics.h", self.abi.prefix)),
			&swift.atomics,
		);
		// What an earlier export wrote may name packages this one has not.
		let go_dir = out.join("go");
		if let Some(go_mod) = go_mod {
			output.file(&go_dir.join("go.mod"), go_mod);
		}
		for (path, text) in go.files {
			output.file(&go_dir.join(path), &text);
		}
		// The header the packages include, inside their module, as a module's zip holds it.
		output.file(&go_dir.join("rt").join(format!("{}.h", self.abi.prefix)), &header);
		output.file(&go_dir.join("rt/rust2/std.h"), crate::c::STD_H);
		// Cargo names a path package's units by its name, version, and path in its
		// workspace, the same for every export of one facade, and judges them fresh by
		// mtimes, which an unchanged file keeps. So two exports in one target directory
		// would share units, and one could build with the other's. A version whose build
		// metadata hashes what cargo compiles separates them; an unchanged export keeps it.
		let mut hasher = StableHasher::new();
		for (path, text) in &output.files {
			if path.extension().is_some_and(|e| e == "rs" || e == "toml") {
				hasher.write_u64(text.len() as u64);
				hasher.write(text.as_bytes());
			}
		}
		let version = format!("0.0.0+{:016x}", Hasher::finish(&hasher));
		let cargo_toml = out.join("Cargo.toml");
		for (path, text) in &mut output.files {
			if *path == cargo_toml {
				*text = manifest(&version);
			}
		}
		Ok(output)
	}
}

/// What the thread of `handle` returned, or its panic, again on this thread.
pub(crate) fn join<T>(handle: std::thread::ScopedJoinHandle<'_, T>) -> T {
	handle.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

/// The path the module directive of the `go.mod` at `path` declares, and the paths of the
/// modules it requires, as the go command reads them.
fn module_path(path: &Path) -> Result<(String, Vec<String>), String> {
	#[derive(serde::Deserialize)]
	struct GoMod {
		#[serde(rename = "Module")]
		module: Option<Module>,
		#[serde(rename = "Require", default)]
		require: Option<Vec<Module>>,
	}
	#[derive(serde::Deserialize)]
	struct Module {
		#[serde(rename = "Path")]
		path: String,
	}
	let output = std::process::Command::new("go")
		.args(["mod", "edit", "-json"])
		.arg(path)
		// Reading a go.mod that names a newer Go must not download that toolchain.
		.env("GOTOOLCHAIN", "local")
		.output()
		.map_err(|err| match err.kind() {
			std::io::ErrorKind::NotFound => format!(
				"the go command is not on PATH: the export reads the module of {} with `go mod edit -json`",
				path.display()
			),
			_ => format!("running go mod edit -json {}: {err}", path.display()),
		})?;
	if !output.status.success() {
		return Err(format!(
			"go mod edit -json {} failed:\n{}",
			path.display(),
			String::from_utf8_lossy(&output.stderr).trim_end()
		));
	}
	let go_mod: GoMod = serde_json::from_slice(&output.stdout)
		.map_err(|err| format!("reading go mod edit -json {}: {err}", path.display()))?;
	let requires = go_mod.require.into_iter().flatten().map(|module| module.path).collect();
	go_mod
		.module
		.map(|module| (module.path, requires))
		.ok_or_else(|| format!("{} declares no module", path.display()))
}

/// How the generated crate's manifest names the directories it depends on: relative to the
/// export, so two checkouts of one commit at other paths write the same manifest, and so
/// cargo hashes the same version into every symbol.
struct Paths {
	/// The export's own directory with no symlink in it, which a relative path reads the
	/// same lexically, as cargo joins it, as through the file system. A path with one, or
	/// none from the export to a directory, as across Windows drives, stays absolute.
	out: Option<PathBuf>,
}

impl Paths {
	fn of(out: &Path) -> Result<Self, String> {
		let physical = rust2_ir::plain(&resolve(out)?);
		let spelled = lexical(&rust2_ir::plain(
			&std::path::absolute(out).map_err(|err| format!("reading {}: {err}", out.display()))?,
		));
		Ok(Self {
			out: (physical == spelled).then_some(physical),
		})
	}

	/// The manifest's spelling of the directory `dir`. It keeps `dir`'s own spelling, which
	/// is part of the identity cargo gives its package: the facade depends on it the same way.
	fn to(&self, dir: &Path) -> Result<String, String> {
		let Some(out) = &self.out else {
			return Ok(dir.display().to_string());
		};
		let spelled = std::path::absolute(dir).map_err(|err| format!("reading {}: {err}", dir.display()))?;
		Ok(relative(out, &lexical(&rust2_ir::plain(&spelled))).unwrap_or_else(|| dir.display().to_string()))
	}

	/// The inline table of the dependency whose keys are `keys`, without default features
	/// when `bare`.
	fn dependency(&self, keys: &str, bare: bool) -> Result<String, String> {
		let mut table: toml::Table = toml::from_str(&format!("dependency = {{ {keys} }}"))
			.map_err(|err| format!("reading the dependency `{keys}`: {err}"))?;
		self.relocate(&mut table)?;
		let dependency = table.get_mut("dependency").and_then(|d| d.as_table_mut());
		let dependency = dependency.expect("the table written above");
		if bare {
			dependency.insert("default-features".to_string(), false.into());
		}
		Ok(toml::Value::Table(dependency.clone()).to_string())
	}

	/// The `[patch]` and `[profile]` tables `patch`, with each path relative, and whether
	/// `RUST2_STD` patched the checkout's runtime in.
	fn patch(&self, patch: &str, bytes: Option<&str>) -> Result<(String, bool), String> {
		let mut table: toml::Table = patch.parse().map_err(|err| format!("reading the patches: {err}"))?;
		let checkout = table.remove("checkout-runtime").is_some();
		if let Some(keys) = bytes {
			let mut dependency: toml::Table = toml::from_str(&format!("dependency = {{ {keys} }}"))
				.map_err(|err| format!("reading the dependency `{keys}`: {err}"))?;
			let dependency = dependency.get_mut("dependency").and_then(|d| d.as_table_mut());
			let mut dependency = dependency.expect("the table written above").clone();
			dependency.remove("package");
			if dependency.contains_key("path") || dependency.contains_key("git") {
				let patch = table.entry("patch").or_insert_with(|| toml::Table::new().into());
				let patch = patch.as_table_mut().expect("[patch] is a table");
				let into = patch.entry("crates-io").or_insert_with(|| toml::Table::new().into());
				let into = into.as_table_mut().expect("a patch's source is a table");
				into.entry("bytes").or_insert_with(|| dependency.into());
			}
		}
		// The runtime `RUST2_STD` patches in is relocated like any other path, so two checkouts
		// that each patch in their own runtime write the same manifest and version.
		self.relocate(&mut table)?;
		let table = toml::to_string(&table).map_err(|err| format!("writing the patches: {err}"))?;
		Ok((table, checkout))
	}

	/// Each `path` in `table`, at any depth, made relative.
	fn relocate(&self, table: &mut toml::Table) -> Result<(), String> {
		for (key, value) in table.iter_mut() {
			match value {
				toml::Value::String(path) if key == "path" => *path = self.to(Path::new(path))?,
				toml::Value::Table(inner) => self.relocate(inner)?,
				_ => {}
			}
		}
		Ok(())
	}
}

/// `path` with its `.` and `..` components applied, with no file system to read.
fn lexical(path: &Path) -> PathBuf {
	let mut out = PathBuf::new();
	for component in path.components() {
		match component {
			std::path::Component::CurDir => {}
			std::path::Component::ParentDir => {
				out.pop();
			}
			component => out.push(component),
		}
	}
	out
}

/// The path from the directory `from` to `to`, both absolute and symlink-free, with `/`
/// between components on every host, or `None` where they share no root, as on two drives.
fn relative(from: &Path, to: &Path) -> Option<String> {
	use std::path::Component::{self, Normal};
	let from: Vec<Component> = from.components().collect();
	let to: Vec<Component> = to.components().collect();
	let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
	// Not even the root, or the drive, is shared.
	if shared == 0 {
		return None;
	}
	let mut parts: Vec<String> = from[shared..].iter().map(|_| "..".to_string()).collect();
	for component in &to[shared..] {
		match component {
			Normal(name) => parts.push(name.to_str()?.to_string()),
			_ => return None,
		}
	}
	Some(if parts.is_empty() {
		".".to_string()
	} else {
		parts.join("/")
	})
}

/// Resolve existing symlinks and missing path components without creating output.
pub(crate) fn resolve(path: &Path) -> Result<PathBuf, String> {
	// Resolved without creating it, since an export the lock refuses writes nothing.
	let absolute = std::path::absolute(path).map_err(|err| format!("reading {}: {err}", path.display()))?;
	let mut out = PathBuf::new();
	for component in absolute.components() {
		if component == std::path::Component::ParentDir {
			out.pop();
		} else {
			out.push(component);
			// A prefix alone names no directory to resolve: Windows reads the verbatim
			// `\\?\C:`, which `canonicalize` spells every path with, as the volume's device.
			if matches!(component, std::path::Component::Normal(_))
				&& out
					.try_exists()
					.map_err(|err| format!("reading {}: {err}", out.display()))?
			{
				out = std::fs::canonicalize(&out).map_err(|err| format!("reading {}: {err}", path.display()))?;
			}
		}
	}
	Ok(out)
}

/// The Go module of an export's packages.
#[derive(serde::Serialize)]
pub(crate) struct GoModule {
	/// Its path.
	pub(crate) module: String,
	/// The `go.mod` the export writes in `go/`, if no module above it holds the packages.
	pub(crate) go_mod: Option<String>,
}

/// The import path of `<out>/go`, from the `go.mod` of the module it is in, as Go finds it:
/// its own, which the export keeps as it is but for one in its own form, which it brings to
/// this checkout's requirement of rust2-std's Go module, and one requiring no version of it,
/// which gains that requirement; or one above it, which its caller has require it; or else the
/// module `prefix`, with the `go.mod` declaring it there and requiring rust2-std's Go module.
/// The `go.mod` to write in `go/` comes with it.
pub(crate) fn go_module(out: &Path, prefix: &str) -> Result<GoModule, String> {
	let out = resolve(out)?;
	// rust2-std's Go module, which the packages import, at least at this checkout's version.
	let require = format!("\nrequire {} {}\n", crate::go::std_module(), crate::go::std_version());
	let default = format!("module {prefix}\n\ngo 1.24\n{require}");
	let own = out.join("go").join("go.mod");
	if own.is_file() {
		let text = std::fs::read_to_string(&own).map_err(|err| format!("reading {}: {err}", own.display()))?;
		// One in the form the export writes, as the release builder writes it too, needs no
		// go command to read, and requires at least this checkout's std version: a newer patch
		// on its ABI's line stays, as a caller's pin of a fix. One an earlier std ABI's export
		// wrote, requiring that ABI's module path, is brought to this one's.
		let requires = format!("\nrequire {} ", crate::go::std_module());
		let mut require = require;
		// The patch of `version`, `v<abi>.<patch>.0`, on std ABI `abi`'s line.
		let patch = |abi: u32, version: &str| {
			let rest = version.strip_prefix(&format!("v{abi}."))?.strip_suffix(".0")?;
			rest.parse::<u64>().ok().filter(|patch| patch.to_string() == rest)
		};
		let bare = match text.split_once(&requires) {
			None => (1..STD_ABI)
				.find_map(|abi| {
					let (head, version) = text.split_once(&format!("\nrequire {} ", crate::go::std_module_of(abi)))?;
					version.strip_suffix('\n').and_then(|v| patch(abi, v)).map(|_| head)
				})
				.or(Some(text.as_str())),
			Some((head, version)) => {
				let theirs = version.strip_suffix('\n').and_then(|v| patch(STD_ABI, v));
				let ours =
					patch(STD_ABI, &crate::go::std_version()).expect("std.json's Go version is on the std ABI's line");
				if theirs.is_some_and(|theirs| theirs > ours) {
					require = format!("{requires}{}", version);
				}
				theirs.map(|_| head)
			}
		};
		let plain = (bare.and_then(|bare| bare.strip_prefix("module ")))
			.and_then(|rest| rest.strip_suffix("\n\ngo 1.24\n"))
			.filter(|path| {
				!path.is_empty()
					&& !path.contains("//")
					&& path.chars().all(|c| c.is_ascii_alphanumeric() || "._~/-".contains(c))
			});
		return Ok(match plain {
			Some(path) => GoModule {
				module: path.to_string(),
				go_mod: Some(format!("module {path}\n\ngo 1.24\n{require}")),
			},
			// The packages import rust2-std's Go module, which a caller's go.mod requiring no
			// version of it gains, at this checkout's version.
			None => {
				let (module, requires) = module_path(&own)?;
				let go_mod = if requires.contains(&crate::go::std_module()) {
					text
				} else {
					format!("{}\n{require}", text.trim_end_matches('\n'))
				};
				GoModule {
					module,
					go_mod: Some(go_mod),
				}
			}
		});
	}
	for dir in out.ancestors() {
		let path = dir.join("go.mod");
		if !path.is_file() {
			continue;
		}
		let (module, _) = module_path(&path)?;
		let rest = out.join("go");
		let rest = rest.strip_prefix(dir).expect("an ancestor holds it");
		let rest: Vec<String> = rest
			.components()
			.map(|c| c.as_os_str().to_string_lossy().into_owned())
			.collect();
		return Ok(GoModule {
			module: format!("{module}/{}", rest.join("/")),
			go_mod: None,
		});
	}
	Ok(GoModule {
		module: prefix.to_string(),
		go_mod: Some(default),
	})
}

struct Gen<'a> {
	abi: &'a Abi<'a>,
	/// The exported packages, for the docs.
	packages: String,
	/// The header's contract, which `<prefix>_contract` returns.
	contract: u64,
	/// The name the crate depends on the facade by.
	dependency: String,
	/// Whether the function being written returns a borrow lent from its receiver's
	/// handle, which `lender` holds.
	lends: bool,
	/// Whether the value being lowered is what an exclusive lend returns, whose handle
	/// holds the receiver's borrow `a_self_loan` holds.
	holding: Cell<bool>,
	/// The C function whose body this emits, which a borrow its call, future, or returned
	/// value holds past a shared call names as its holder, or none.
	holder: RefCell<Option<String>>,
	/// The targets of the item being written, which compile what names its Rust types.
	on: On,
	out: String,
	/// Whether the code being written returns a failed check as an `Err`, with `?`, rather
	/// than aborting, as a function with a `status` does.
	checking: Cell<bool>,
	/// Whether the argument being lifted had its moved handles reserved, so its lift moves
	/// their values out unchecked.
	reserved: Cell<bool>,
	/// Whether the API serves the web, whose glue the crate's `web` feature builds.
	web: bool,
	/// Whether the API serves Node, whose addon the crate's `node` feature builds.
	node: bool,
	/// The Python glue's functions telling which variant an object that is an enum holds.
	variants: String,
	/// Where each C function's `C-unwind` body is named under `kotlin`: no C name is it or
	/// starts with it and a `_`.
	unwind: String,
	/// Whether the C functions being written are ones only C calls, which [`C_ONLY`] gates.
	c_only: bool,
}

impl Gen<'_> {
	/// A C type, or anything else every target compiles.
	fn line(&mut self, line: impl AsRef<str>) {
		self.out.push_str(line.as_ref());
		self.out.push('\n');
	}

	fn cfg(&self, on: On) -> Option<String> {
		self.abi.cfg(on)
	}

	/// What names the facade's types, on the targets of the item being written.
	fn item(&mut self, item: String) {
		if let Some(cfg) = self.cfg(self.on) {
			self.out.push_str(&format!("#[cfg({cfg})]\n"));
		}
		self.line(item);
	}

	/// A C function, which on a target its item is not on fails when called: the binding
	/// serves those targets too, and checks a call's target before making it.
	fn export(&mut self, function: String) {
		let only = if self.c_only { C_ONLY } else { "" };
		let Some(cfg) = self.cfg(self.on) else {
			self.out.push_str(only);
			return self.line(function);
		};
		let at = function.find(" extern \"C\" fn ").expect("a C function");
		let head = &function[..at + function[at..].find(" {\n").expect("a C function's body")];
		let name = &head[head.rfind(" fn ").expect("a C function") + 4..];
		let name = &name[..name.find('(').expect("a C function's parameters")];
		// The lint after `no_mangle`, which `unwinding` reads first.
		let head = head.strip_prefix(NO_MANGLE).expect("an exported C function");
		let stub = format!(
			"#[cfg(not({cfg}))]\n{NO_MANGLE}#[allow(unused_variables, reason = \"a call fails before reading any\")]\n{head} {{\n\trt::fail(\"{name}\", \"it is not on this library's target\")\n}}\n"
		);
		self.out.push_str(&format!("{only}#[cfg({cfg})]\n"));
		self.line(function);
		self.out.push_str(only);
		self.line(stub);
	}

	/// The `#[cfg]` of a match arm for `variant`, if not on every target.
	fn arm(&self, on: On) -> String {
		self.cfg(on)
			.map(|cfg| format!("\n\t\t#[cfg({cfg})]"))
			.unwrap_or_default()
	}

	/// A Rust path of the facade's, through the crate's dependency on it, or on the crate
	/// its second segment names, where the facade does not re-export that crate.
	fn path(&self, path: &[String]) -> String {
		match self.abi.api.reached.iter().find(|r| path.get(1) == Some(&r.krate)) {
			Some(r) => {
				format!("::{}", reached(&r.krate))
					+ &path[2..].iter().map(|s| format!("::{}", ident(s))).collect::<String>()
			}
			None => {
				format!("::{}", self.dependency)
					+ &path[1..].iter().map(|s| format!("::{}", ident(s))).collect::<String>()
			}
		}
	}

	/// `e`, a check's `Result`: its value, returning the failure from the function being
	/// written if it takes a `status`, else aborting.
	fn checked(&self, e: &str) -> String {
		match self.checking.get() {
			true => format!("{e}?"),
			false => format!("rt::check({e}, w)"),
		}
	}

	/// Whether lifting a value of `ty` checks a handle that can fail.
	fn checks(&self, ty: &Type) -> bool {
		let mut handles = Vec::new();
		self.abi.api.handles(ty, &mut handles, &mut Vec::new());
		handles.iter().any(|&i| self.abi.checked[i])
	}

	/// Whether `ty` moves an object's value out of its handle, as passed by value, held
	/// alone or in any value.
	fn moves(&self, ty: &Type) -> bool {
		self.holds(ty, &|i| !self.abi.api.objects[i].copy, &mut Vec::new())
	}

	/// Whether lifting `ty` within a moved argument reserves anything into `takes`: a value
	/// it moves out, or a checked `Copy` one it copies.
	fn reserves(&self, ty: &Type) -> bool {
		let pick = |i: usize| !self.abi.api.objects[i].copy || self.abi.checked[i];
		self.holds(ty, &pick, &mut Vec::new())
	}

	/// Whether a value of `ty`, passed by value, holds an object whose index `pick` picks.
	fn holds(&self, ty: &Type, pick: &dyn Fn(usize) -> bool, seen: &mut Vec<(bool, usize)>) -> bool {
		let api = self.abi.api;
		match ty {
			Type::Object(i) => pick(*i),
			// An owned handle's value moves into the `Arc`, so it is reserved as a move.
			Type::Option(inner) | Type::Box(inner) | Type::List(_, inner) | Type::Arc(inner) => {
				self.holds(inner, pick, seen)
			}
			Type::Result(ok, err) => self.holds(ok, pick, seen) || self.holds(err, pick, seen),
			Type::Tuple(elements) => elements.iter().any(|ty| self.holds(ty, pick, seen)),
			Type::Record(i) if !seen.contains(&(false, *i)) => {
				seen.push((false, *i));
				(api.records[*i].fields.iter()).any(|f| self.holds(&f.ty, pick, seen))
			}
			Type::Enum(i) if !seen.contains(&(true, *i)) => {
				seen.push((true, *i));
				(api.enums[*i].variants.iter().flat_map(|v| &v.fields)).any(|f| self.holds(&f.ty, pick, seen))
			}
			_ => false,
		}
	}

	/// Whether lifting a value of `ty` with `take` can take a buffer C handed Rust. A list's
	/// items are only read, so a list takes none.
	fn takes_bufs(&self, ty: &Type, seen: &mut Vec<(bool, usize)>) -> bool {
		let api = self.abi.api;
		match ty {
			_ if Abi::is_buf(ty) => true,
			Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) => self.takes_bufs(inner, seen),
			Type::Result(ok, err) => self.takes_bufs(ok, seen) || self.takes_bufs(err, seen),
			Type::Tuple(elements) => elements.iter().any(|ty| self.takes_bufs(ty, seen)),
			Type::Record(i) if !seen.contains(&(false, *i)) => {
				seen.push((false, *i));
				(api.records[*i].fields.iter()).any(|f| self.takes_bufs(&f.ty, seen))
			}
			Type::Enum(i) if !seen.contains(&(true, *i)) => {
				seen.push((true, *i));
				(api.enums[*i].variants.iter().flat_map(|v| &v.fields)).any(|f| self.takes_bufs(&f.ty, seen))
			}
			_ => false,
		}
	}

	/// The statement freeing each buffer a lift of the C value `e` of type `ty` with `take`
	/// would take, leaving its handles to the caller: what a refused call does with an
	/// argument it never lifted.
	fn release(&self, ty: &Type, e: &str) -> Option<String> {
		match ty {
			_ if Abi::is_buf(ty) => Some(format!("unsafe {{ {e}.free() }};")),
			Type::Option(inner) => match inner.base() {
				base if Abi::nullable(base) => self.release(inner, e),
				_ => (self.release(inner, &format!("{e}.value"))).map(|free| format!("if {e}.some {{ {free} }}")),
			},
			Type::Box(inner) | Type::Ref(_, inner) => self.release(inner, e),
			Type::Result(ok, err) => {
				let ok = self.release(ok, &format!("{e}.value"));
				let err = self.release(err, &format!("{e}.error"));
				(ok.is_some() || err.is_some()).then(|| {
					format!(
						"if {e}.ok {{ {} }} else {{ {} }}",
						ok.unwrap_or_default(),
						err.unwrap_or_default()
					)
				})
			}
			Type::Tuple(elements) => {
				let frees: Vec<String> = (elements.iter().enumerate())
					.filter_map(|(n, ty)| self.release(ty, &format!("{e}._{n}")))
					.collect();
				(!frees.is_empty()).then(|| frees.join(" "))
			}
			Type::Record(i) if self.takes_bufs(ty, &mut Vec::new()) => {
				Some(format!("release_{}(&{e});", self.abi.record(*i)))
			}
			Type::Enum(i) if !self.abi.api.enums[*i].plain() && self.takes_bufs(ty, &mut Vec::new()) => {
				Some(format!("release_{}(&{e});", self.abi.enumeration(*i)))
			}
			_ => None,
		}
	}

	/// Whether an argument of `ty` is reserved though it moves nothing: its lift can fail a
	/// check and takes a buffer, so every check runs before any buffer is taken. A borrowed
	/// object takes none.
	fn refusable(&self, ty: &Type) -> bool {
		let value = match ty {
			Type::Ref(_, inner) => inner,
			Type::Option(inner) => match &**inner {
				Type::Ref(_, inner) => inner,
				_ => ty,
			},
			_ => ty,
		};
		!matches!(value, Type::Object(_)) && self.checks(value) && self.takes_bufs(value, &mut Vec::new())
	}

	/// The statement reserving into `takes` each value an argument `e` of type `ty` moves
	/// out, and borrowing each checked `Copy` one it copies, so the move happens only once
	/// every check passed, and no check after it can fail.
	fn reserve(&self, ty: &Type, e: &str) -> String {
		match ty {
			Type::Object(i) if !self.abi.api.objects[*i].copy => {
				self.checked(&format!(
					"unsafe {{ rt::Object::<{}>::reserve({e}, takes, w) }}",
					self.object_path(*i)
				)) + ";"
			}
			Type::Object(i) if self.abi.checked[*i] => {
				let hold = match self.abi.api.objects[*i].sync {
					true => "hold",
					false => "hold_local",
				};
				self.checked(&format!(
					"unsafe {{ rt::Object::<{}>::{hold}({e}, takes, w) }}",
					self.object_path(*i)
				)) + ";"
			}
			Type::Object(_) => String::new(),
			Type::Record(i) => self.checked(&format!("reserve_{}(&{e}, takes, w)", self.abi.record(*i))) + ";",
			Type::Enum(i) => self.checked(&format!("reserve_{}(&{e}, takes, w)", self.abi.enumeration(*i))) + ";",
			// A borrowed record is lifted from its C value as an owned one is.
			Type::Box(inner) | Type::Ref(_, inner) => self.reserve(inner, e),
			Type::Arc(inner) => {
				let Type::Object(i) = **inner else {
					unreachable!("an Arc is of an object")
				};
				self.checked(&format!(
					"unsafe {{ rt::Object::<{}>::reserve_arc({e}, takes, w) }}",
					self.object_path(i)
				)) + ";"
			}
			// Only a side that reserves anything, as a tuple's elements: a record or enum
			// that holds no handle has no reserve of its own.
			Type::Result(ok, err) => {
				let side = |ty: &Type, field: &str| match self.reserves(ty) {
					true => self.reserve(ty, &format!("{e}.{field}")),
					false => String::new(),
				};
				format!(
					"if {e}.ok {{ {} }} else {{ {} }}",
					side(ok, "value"),
					side(err, "error")
				)
			}
			Type::Option(inner) => match inner.base() {
				Type::Object(_) => format!("if !{e}.is_null() {{ {} }}", self.reserve(inner, e)),
				base if Abi::nullable(base) => format!("if !{e}.is_none() {{ {} }}", self.reserve(inner, e)),
				_ => format!("if {e}.some {{ {} }}", self.reserve(inner, &format!("{e}.value"))),
			},
			Type::List(_, inner) => format!(
				"for c in unsafe {{ {e}.items(w) }} {{ {} }}",
				self.reserve(inner, "(*c)")
			),
			Type::Tuple(elements) => (elements.iter().enumerate())
				.filter(|(_, ty)| self.reserves(ty))
				.map(|(n, ty)| self.reserve(ty, &format!("{e}._{n}")))
				.collect::<Vec<_>>()
				.join(" "),
			_ => String::new(),
		}
	}

	/// What an object's handle holds: its Rust type, with its lifetimes `'static`, wrapped
	/// in `rt::Unsent` if it is not `Send`, which keeps it on its thread.
	fn object_path(&self, i: usize) -> String {
		match self.abi.api.objects[i].send {
			true => self.rust(&Type::Object(i)),
			false => format!("rt::Unsent<{}>", self.rust(&Type::Object(i))),
		}
	}

	/// A new handle owning `e`, a value of object `i`'s type.
	fn new_object(&self, i: usize, e: &str) -> String {
		match self.abi.api.objects[i].send {
			true => format!("rt::Object::new({e})"),
			false => format!("rt::Object::unsent({e})"),
		}
	}

	/// The Rust spelling of a type a callback's method takes or returns, a type argument, or
	/// a foreign future's output: a type with its instance's arguments, and an object's
	/// lifetimes `'static`.
	fn rust(&self, ty: &Type) -> String {
		let api = self.abi.api;
		let generic = |path: &[String], lifetimes: usize, args: &[Type]| {
			let path = self.path(path);
			let mut params = vec!["'static".to_string(); lifetimes];
			params.extend(args.iter().map(|arg| self.rust(arg)));
			match params.is_empty() {
				true => path,
				false => format!("{path}::<{}>", params.join(", ")),
			}
		};
		match ty {
			Type::Unit => "()".to_string(),
			Type::Bool => "bool".to_string(),
			Type::Int(int) => int.rust().to_string(),
			Type::NonZero(int) => format!("::std::num::NonZero<{}>", int.rust()),
			Type::U128 => "u128".to_string(),
			Type::I128 => "i128".to_string(),
			Type::NonZeroU128 => "::std::num::NonZero<u128>".to_string(),
			Type::NonZeroI128 => "::std::num::NonZero<i128>".to_string(),
			Type::F32 => "f32".to_string(),
			Type::F64 => "f64".to_string(),
			Type::Char => "char".to_string(),
			Type::Str => "str".to_string(),
			Type::String => "::std::string::String".to_string(),
			Type::Slice => "[u8]".to_string(),
			Type::Vec => "::std::vec::Vec<u8>".to_string(),
			Type::Bytes => "::bytes::Bytes".to_string(),
			Type::Duration => "::std::time::Duration".to_string(),
			Type::Array(n) => format!("[u8; {n}]"),
			Type::Path => "::std::path::Path".to_string(),
			Type::PathBuf => "::std::path::PathBuf".to_string(),
			Type::SocketAddr(Family::Any) => "::std::net::SocketAddr".to_string(),
			Type::SocketAddr(Family::V4) => "::std::net::SocketAddrV4".to_string(),
			Type::SocketAddr(Family::V6) => "::std::net::SocketAddrV6".to_string(),
			Type::IpAddr(Family::Any) => "::std::net::IpAddr".to_string(),
			Type::IpAddr(Family::V4) => "::std::net::Ipv4Addr".to_string(),
			Type::IpAddr(Family::V6) => "::std::net::Ipv6Addr".to_string(),
			Type::List(c, inner) => match (c, &**inner) {
				// A map's items are its key and value.
				(Collection::BTreeMap | Collection::HashMap | Collection::JsonMap, Type::Tuple(pair)) => {
					format!("{}<{}, {}>", collection(*c), self.rust(&pair[0]), self.rust(&pair[1]))
				}
				(Collection::SmallVec(n), _) => format!("{}<[{}; {n}]>", collection(*c), self.rust(inner)),
				(Collection::Box, _) => format!("{}<[{}]>", collection(*c), self.rust(inner)),
				(Collection::Slice, _) => format!("[{}]", self.rust(inner)),
				(Collection::Array(n), _) => format!("[{}; {n}]", self.rust(inner)),
				(Collection::IterRef, Type::String) => format!("{}<&str>", collection(*c)),
				(Collection::IterRef, _) => format!("{}<&[u8]>", collection(*c)),
				_ => format!("{}<{}>", collection(*c), self.rust(inner)),
			},
			Type::Option(inner) => format!("Option<{}>", self.rust(inner)),
			Type::Result(ok, err) => result_type(self.rust(ok), self.rust(err)),
			Type::Arc(inner) => format!("::std::sync::Arc<{}>", self.rust(inner)),
			// A trailing comma keeps a tuple of one element a tuple.
			Type::Tuple(elements) => format!(
				"({},)",
				elements.iter().map(|ty| self.rust(ty)).collect::<Vec<_>>().join(", ")
			),
			Type::Ref(Mutability::Not, inner) => format!("&{}", self.rust(inner)),
			Type::Ref(Mutability::Mut, inner) => format!("&mut {}", self.rust(inner)),
			Type::Box(inner) => format!("::std::boxed::Box<{}>", self.rust(inner)),
			Type::Range(int) => format!("::std::ops::Range<{}>", int.rust()),
			Type::Bound(int) => format!("::std::ops::Bound<{}>", int.rust()),
			Type::Bounds(int) => format!("(::std::ops::Bound<{0}>, ::std::ops::Bound<{0}>)", int.rust()),
			Type::Record(i) => match &api.records[*i].opaque {
				Some(opaque) if opaque.foreign => foreign_path(&api.records[*i].path),
				Some(opaque) => generic(&api.records[*i].path, opaque.lifetimes, &api.records[*i].args),
				None => generic(&api.records[*i].path, 0, &api.records[*i].args),
			},
			Type::Enum(i) if api.enums[*i].foreign => foreign_path(&api.enums[*i].path),
			Type::Enum(i) => generic(&api.enums[*i].path, 0, &api.enums[*i].args),
			Type::Object(i) if let Some(held) = api.objects[*i].opaque => match held {
				Held::Arc => "rt::Opaque".to_string(),
				Held::Value => "rt::Owned".to_string(),
			},
			Type::Object(i) if api.objects[*i].foreign => foreign_path(&api.objects[*i].path),
			Type::Object(i) => generic(&api.objects[*i].path, api.objects[*i].lifetimes, &api.objects[*i].args),
			// A negative argument is an expression, which Rust takes only in braces.
			Type::Const(Literal::Int(_, v)) if *v < 0 => format!("{{{v}}}"),
			Type::Const(value) => value.to_string(),
			other => unreachable!("no callback or type argument is {other:?}"),
		}
	}

	/// The Rust value of type `ty` that the C value `e` holds. `take` is the Rust `bool`
	/// whether `e` was handed over, as a value passed by value is, so a buffer in it with an
	/// owner is taken without a copy; else what it holds is copied out, and it stays the
	/// caller's.
	fn lift(&self, ty: &Type, e: &str, take: &str) -> String {
		match ty {
			Type::Const(_) => unreachable!("a const argument is no value"),
			Type::Unit => e.to_string(),
			Type::Bool | Type::Int(_) | Type::F32 | Type::F64 => e.to_string(),
			Type::NonZero(_) => {
				format!("::std::num::NonZero::new({e}).unwrap_or_else(|| rt::fail(w, \"a NonZero is zero\"))")
			}
			Type::Char => format!("rt::char({e}, w)"),
			Type::Str | Type::String => format!("unsafe {{ {e}.string_in(w, {take}) }}"),
			Type::Slice | Type::Vec => format!("unsafe {{ {e}.vec_in(w, {take}) }}"),
			Type::Bytes => format!("unsafe {{ {e}.bytes_in(w, {take}) }}"),
			Type::Path | Type::PathBuf => format!("unsafe {{ {e}.path_in(w, {take}) }}"),
			Type::U128 => format!("{e}.lift()"),
			// Its bits, read as signed.
			Type::I128 => format!("({e}.lift() as i128)"),
			Type::NonZeroU128 => {
				format!("::std::num::NonZero::new({e}.lift()).unwrap_or_else(|| rt::fail(w, \"a NonZero is zero\"))")
			}
			Type::NonZeroI128 => format!(
				"::std::num::NonZero::new({e}.lift() as i128).unwrap_or_else(|| rt::fail(w, \"a NonZero is zero\"))"
			),
			Type::Array(_) => format!("{e}.items"),
			Type::Duration => format!("{e}.lift(w)"),
			Type::SocketAddr(Family::Any) | Type::IpAddr(Family::Any) => format!(
				"/* SAFETY: the header reads the member its `v6` names, which the C side wrote. */ unsafe {{ {e}.lift() }}"
			),
			Type::SocketAddr(_) | Type::IpAddr(_) => format!("{e}.lift()"),
			Type::Waker => format!(
				"/* SAFETY: the header hands the call this waker, which it now owns, and its functions may be called from any thread. */ unsafe {{ {e}.lift() }}"
			),
			Type::Future => format!(
				"/* SAFETY: the header hands the call this future, which it now owns, and its functions may be called from any thread, one at a time. */ unsafe {{ {e}.lift(w) }}"
			),
			Type::PayloadFuture(_) => format!(
				"/* SAFETY: the header hands the call this future, which it now owns, and its functions may be called from any thread, one at a time; a ready poll writes the payload it hands over. */ unsafe {{ rt::ForeignOutput {{ poll: {e}.poll, free: {e}.free, data: {e}.data }}.lift(w, payload_in) }}"
			),
			Type::ValueFuture(output) => format!(
				"/* SAFETY: the header hands the call this future, which it now owns, and its functions may be called from any thread, one at a time; a ready poll sets its slot, of its output, through its setter. */ unsafe {{ rt::ForeignSlot {{ poll: {e}.poll, free: {e}.free, data: {e}.data }}.lift::<{}>(w) }}",
				self.output_rust(output)
			),
			Type::Payload => unreachable!("a payload is only returned"),
			Type::Reader => format!(
				"/* SAFETY: the header lends the call this reader, whose functions may be called from any thread, one at a time, until it returns. */ unsafe {{ {e}.lift(w) }}"
			),
			Type::Jni(_) => unreachable!("a JNI value is lent by `function`"),
			// A block is copied out whole.
			Type::List(c, _) if ty.block().is_some() => {
				let items = format!("unsafe {{ {e}.items(w) }}");
				match c {
					Collection::Box => format!("::std::boxed::Box::<[_]>::from({items})"),
					Collection::Array(n) => array(*n, &format!("::std::vec::Vec::<_>::from({items})")),
					Collection::VecDeque | Collection::BinaryHeap | Collection::SmallVec(_) => {
						format!("{}::from(::std::vec::Vec::<_>::from({items}))", collection(*c))
					}
					// A slice no call borrows in place is lifted into a `Vec`, lent as one.
					_ => format!("::std::vec::Vec::<_>::from({items})"),
				}
			}
			// An iterator iterates the `Vec` of its items.
			Type::List(Collection::Iter, inner) => format!(
				"::std::iter::IntoIterator::into_iter({})",
				self.lift(&Type::List(Collection::Vec, inner.clone()), e, take)
			),
			Type::List(Collection::IterRef, _) => unreachable!("an iterator of borrows is lent by `arg`"),
			Type::List(c, inner) => {
				let collected = match c {
					Collection::BTreeMap | Collection::HashMap | Collection::JsonMap => {
						format!("{}<_, _>", collection(*c))
					}
					Collection::Box => format!("{}<[_]>", collection(*c)),
					Collection::Vec | Collection::Slice | Collection::Array(_) => {
						format!("{}<_>", collection(Collection::Vec))
					}
					Collection::SmallVec(n) => format!("{}<[_; {n}]>", collection(*c)),
					Collection::BTreeSet | Collection::HashSet | Collection::VecDeque | Collection::BinaryHeap => {
						format!("{}<_>", collection(*c))
					}
					Collection::Iter | Collection::IterRef => unreachable!("{c:?} is lifted apart"),
				};
				// An array is collected into a `Vec`, then checked for its length.
				let sized = |items: String| match c {
					Collection::Array(n) => array(*n, &items),
					_ => items,
				};
				// An array's items are behind its pointer, so only read.
				let lifted = self.lift(inner, "(*c)", "false");
				// A failed check inside returns from the closure each item lifts in.
				let fails = !self.reserved.get() && (self.checks(inner) || self.moves(inner));
				sized(match self.checking.get() && fails {
					true => format!(
						"unsafe {{ {e}.items(w) }}.iter().map(|c| -> ::std::result::Result<_, rt::Status> {{ Ok({lifted}) }}).collect::<::std::result::Result<{collected}, rt::Status>>()?"
					),
					false => format!("unsafe {{ {e}.items(w) }}.iter().map(|c| {lifted}).collect::<{collected}>()"),
				})
			}
			// A foreign enum's option converts into its filter, as `tracing::LevelFilter`.
			Type::Option(inner) if self.filtered(inner) => format!(
				"::std::convert::From::from(if {e}.some {{ Some({}) }} else {{ None }})",
				self.lift(inner, &format!("{e}.value"), take)
			),
			Type::Option(inner) => match inner.base() {
				Type::Object(_) => format!(
					"if {e}.is_null() {{ None }} else {{ Some({}) }}",
					self.lift(inner, e, take)
				),
				base if Abi::nullable(base) => {
					format!(
						"if {e}.is_none() {{ None }} else {{ Some({}) }}",
						self.lift(inner, e, take)
					)
				}
				_ => format!(
					"if {e}.some {{ Some({}) }} else {{ None }}",
					self.lift(inner, &format!("{e}.value"), take)
				),
			},
			Type::Box(inner) => format!("::std::boxed::Box::new({})", self.lift(inner, e, take)),
			Type::Result(ok, err) => {
				let side = |ty: &Type, field: &str| match ty {
					Type::Unit => "()".to_string(),
					ty => self.lift(ty, &format!("{e}.{field}"), take),
				};
				format!(
					"if {e}.ok {{ Ok({}) }} else {{ Err({}) }}",
					side(ok, "value"),
					side(err, "error")
				)
			}
			// The `Arc` the handle shares, or the one its owned value moves into.
			Type::Arc(inner) => {
				let Type::Object(i) = **inner else {
					unreachable!("an Arc is of an object")
				};
				let path = self.object_path(i);
				match self.reserved.get() {
					true => format!("unsafe {{ rt::Object::<{path}>::taken_arc({e}) }}"),
					false => self.checked(&format!("unsafe {{ rt::Object::<{path}>::arc_of({e}, w) }}")),
				}
			}
			Type::Ref(_, inner) => self.lift(inner, e, take),
			// Reserved, its checked copies passed their checks.
			Type::Record(i) if self.reserved.get() && self.reserves(ty) => {
				format!("lift_{}_taken(&{e}, w, {take})", self.abi.record(*i))
			}
			Type::Enum(i) if self.reserved.get() && self.reserves(ty) => {
				format!("lift_{}_taken(&{e}, w, {take})", self.abi.enumeration(*i))
			}
			Type::Record(i) => match self.checks(ty) {
				true => self.checked(&format!("lift_{}(&{e}, w, {take})", self.abi.record(*i))),
				false => format!("lift_{}(&{e}, w, {take})", self.abi.record(*i)),
			},
			Type::Enum(i) => match (self.abi.api.enums[*i].plain(), self.checks(ty)) {
				(true, _) => format!("lift_{}({e}, w)", self.abi.enumeration(*i)),
				(false, true) => self.checked(&format!("lift_{}(&{e}, w, {take})", self.abi.enumeration(*i))),
				(false, false) => format!("lift_{}(&{e}, w, {take})", self.abi.enumeration(*i)),
			},
			Type::Object(i) => {
				let object = &self.abi.api.objects[*i];
				let path = match object.opaque {
					Some(Held::Arc) => "rt::Opaque".to_string(),
					Some(Held::Value) => "rt::Owned".to_string(),
					None => self.object_path(*i),
				};
				let value = match (object.copy, self.reserved.get()) {
					// One no export can misuse is copied out uncounted, as it is borrowed.
					(true, _) if !self.abi.checked[*i] => format!("*unsafe {{ rt::Object::<{path}>::peek({e}, w) }}"),
					// Reserved, it is borrowed until the call's moves are made.
					(true, true) => format!("unsafe {{ rt::Object::<{path}>::held({e}) }}"),
					(true, _) => format!(
						"*{}",
						self.checked(&format!(
							"unsafe {{ rt::Object::<{path}>::{}({e}, w) }}",
							self.shared(*i)
						))
					),
					(false, true) => format!("unsafe {{ rt::Object::<{path}>::taken({e}) }}"),
					(false, false) => self.checked(&format!("unsafe {{ rt::Object::<{path}>::take({e}, w) }}")),
				};
				match object.opaque {
					Some(Held::Arc) => format!("{value}.arc(w)"),
					Some(Held::Value) => format!("{value}.take(w)"),
					None if !object.send => format!("rt::Unsent::into_inner({value})"),
					None => value,
				}
			}
			Type::Callback(i, form) => abi::dyn_wrap(*form, &format!("Foreign_{}({e})", self.abi.callback(*i))),
			Type::Closure(closure) => self.closure(closure, e),
			Type::Range(_) => format!("{e}.lift()"),
			Type::Bound(_) | Type::Bounds(_) => format!("{e}.lift(w)"),
			Type::Tuple(elements) => {
				// The trailing comma makes `(x,)` a tuple, not parentheses.
				let lifted: Vec<String> = (elements.iter().enumerate())
					.map(|(n, ty)| format!("{},", self.lift(ty, &format!("{e}._{n}"), take)))
					.collect();
				format!("({})", lifted.concat())
			}
		}
	}

	/// The Rust closure calling the function C implements as `e`, with its data `e_data`,
	/// which lends each object the closure takes as a handle for that call. A kept one frees
	/// its data with `e_free` once dropped.
	fn closure(&self, closure: &Closure, e: &str) -> String {
		// A failed check of what it returns has no caller to return to.
		let checking = self.checking.replace(false);
		let made = self.closure_body(closure, e);
		self.checking.set(checking);
		made
	}

	fn closure_body(&self, closure: &Closure, e: &str) -> String {
		let typed: Vec<String> = (closure.params.iter().enumerate())
			.map(|(n, ty)| format!("c{n}: {}", self.rust(ty)))
			.collect();
		// Each object the closure borrows, and how it is lent.
		let lent = |ty: &Type| match ty {
			Type::Ref(m, inner) => match (&**inner, m) {
				(&Type::Object(i), Mutability::Mut) if !self.abi.api.objects[i].send => Some((i, "lend_mut_unsent")),
				(&Type::Object(i), Mutability::Mut) => Some((i, "lend_mut")),
				(&Type::Object(i), Mutability::Not) if !self.abi.api.objects[i].send => Some((i, "lend_unsent")),
				(&Type::Object(i), Mutability::Not) if self.abi.api.objects[i].sync => Some((i, "lend")),
				(&Type::Object(i), Mutability::Not) => Some((i, "lend_local")),
				_ => None,
			},
			_ => None,
		};
		let mut args: Vec<String> = std::iter::once("data.get()".to_string())
			.chain(closure.params.iter().enumerate().map(|(n, ty)| match lent(ty) {
				Some(_) => format!("h{n}"),
				None => self.view(ty, &format!("c{n}")),
			}))
			.collect();
		// A `Result` writes its value and its error through out pointers.
		let mut outs = String::new();
		if let Some(err) = &closure.err {
			if closure.ok != Type::Unit {
				outs.push_str(&format!(
					"let mut out = ::std::mem::MaybeUninit::<{}>::zeroed();\n\t\t\t",
					rs(&self.abi.ty(&closure.ok))
				));
				args.push("out.as_mut_ptr()".to_string());
			}
			outs.push_str(&format!(
				"let mut err = ::std::mem::MaybeUninit::<{}>::zeroed();\n\t\t\t",
				rs(&self.abi.ty(err))
			));
			args.push("err.as_mut_ptr()".to_string());
		}
		let mut call = format!("unsafe {{ f({}) }}", args.join(", "));
		for (n, ty) in closure.params.iter().enumerate().rev() {
			if let Some((i, lend)) = lent(ty) {
				call = format!("rt::Object::<{}>::{lend}(c{n}, w, |h{n}| {call})", self.object_path(i));
			}
		}
		let ret = self.rust(&closure.ok);
		let (ret, lifted) = match &closure.err {
			None => (ret, self.returned(&closure.ok, "result")),
			Some(err) => {
				let ok = match closure.ok {
					Type::Unit => "()".to_string(),
					_ => self.returned(&closure.ok, "unsafe { out.assume_init() }"),
				};
				(
					format!("::std::result::Result<{ret}, {}>", self.rust(err)),
					format!(
						"match result {{\n\t\t\t\ttrue => Ok({ok}),\n\t\t\t\tfalse => Err({}),\n\t\t\t}}",
						self.returned(err, "unsafe { err.assume_init() }")
					),
				)
			}
		};
		let data = match closure.kept {
			true => format!(
				"/* SAFETY: the header hands the call this closure, whose `free` frees its data once, from any thread. */ unsafe {{ rt::Kept::new({e}_data, {e}_free) }}"
			),
			false => format!("rt::Data::new({e}_data)"),
		};
		let Ty::Fn(c_params, c_ret) = self.abi.closure(closure) else {
			unreachable!("a closure is a C function")
		};
		let unwinding = fn_pointer("C-unwind", &c_params, &c_ret);
		format!(
			"{{\n\t\tlet f = {e}.unwrap_or_else(|| rt::fail(w, \"a function is null\"));\n\t\t{UNWINDING}\n\t\tlet f = unsafe {{ ::std::mem::transmute::<_, {unwinding}>(f) }};\n\t\tlet data = {data};\n\t\tmove |{}| -> {ret} {{\n\t\t\t{outs}let result = {call};\n\t\t\t{lifted}\n\t\t}}\n\t}}",
			typed.join(", "),
		)
	}

	/// The Rust value a closure C implements returned as the C value `e`, which Rust then
	/// owns, as a buffer `<prefix>_buf_copy` made.
	fn returned(&self, ty: &Type, e: &str) -> String {
		match ty {
			Type::String => format!("unsafe {{ {e}.take_string(w) }}"),
			ty => self.lift(ty, e, "true"),
		}
	}

	/// Whether an option of `ty` may be a foreign enum's filter, such as `tracing::LevelFilter`
	/// of `tracing::Level`, which converts to and from the option.
	fn filtered(&self, ty: &Type) -> bool {
		matches!(ty, Type::Enum(i) if self.abi.api.enums[*i].foreign)
	}

	/// How a call borrows object `i` shared: across threads if it is `Sync`, else on one.
	fn shared(&self, i: usize) -> &'static str {
		match self.abi.api.objects[i].sync {
			true => "borrow",
			false => "borrow_local",
		}
	}

	/// The C value of the Rust value `e` of type `ty`, which the caller frees.
	fn lower(&self, ty: &Type, e: &str) -> String {
		match ty {
			Type::Const(_) => unreachable!("a const argument is no value"),
			Type::Unit => "()".to_string(),
			Type::Bool | Type::Int(_) | Type::F32 | Type::F64 => e.to_string(),
			Type::NonZero(_) => format!("({e}).get()"),
			Type::Char => format!("{e} as u32"),
			Type::Str => format!("rt::Buf::string({e}.to_owned())"),
			// From a `Cow` too, which a return of either may be.
			Type::String => format!("rt::Buf::string(::std::string::String::from({e}))"),
			Type::Slice => format!("rt::Buf::vec({e}.to_vec())"),
			Type::Vec => format!("rt::Buf::vec(::std::vec::Vec::from({e}))"),
			Type::Bytes => format!("rt::Buf::owned({e})"),
			Type::Path => format!("rt::Buf::path_buf({e}.to_path_buf())"),
			Type::PathBuf => format!("rt::Buf::path_buf({e})"),
			Type::U128 => format!("rt::U128::lower({e})"),
			Type::I128 => format!("rt::U128::lower({e} as u128)"),
			Type::NonZeroU128 => format!("rt::U128::lower(({e}).get())"),
			Type::NonZeroI128 => format!("rt::U128::lower(({e}).get() as u128)"),
			Type::Duration => format!("rt::Duration::lower({e})"),
			Type::Array(n) => format!("{} {{ items: {e} }}", self.abi.array(*n)),
			Type::SocketAddr(_) | Type::IpAddr(_) => format!("{}::lower({e})", rs(&self.abi.ty(ty))),
			// A block hands over its own allocation.
			Type::List(Collection::SmallVec(_), _) if ty.block().is_some() => {
				format!("rt::List::owned({e}.into_vec())")
			}
			Type::List(Collection::Box | Collection::Array(_) | Collection::VecDeque | Collection::BinaryHeap, _)
				if ty.block().is_some() =>
			{
				format!("rt::List::owned(::std::vec::Vec::from({e}))")
			}
			Type::List(..) if ty.block().is_some() => format!("rt::List::owned({e})"),
			Type::List(_, inner) => format!(
				"rt::List::owned(::std::iter::IntoIterator::into_iter({e}).map(|v| {}).collect())",
				self.lower(inner, "v")
			),
			Type::Option(inner) => {
				// A foreign enum's filter, as `tracing::LevelFilter`, converts into its option.
				let e = &match self.filtered(inner) {
					true => format!("::std::option::Option::<{}>::from({e})", self.rust(inner)),
					false => e.to_string(),
				};
				let none = match inner.base() {
					Type::Object(_) => "::std::ptr::null()".to_string(),
					base if Abi::is_buf(base) => "rt::Buf::NONE".to_string(),
					Type::List(..) => "rt::List::NONE".to_string(),
					_ => {
						let name = self.abi.option(inner);
						return format!(
							"match {e} {{ Some(v) => {name} {{ some: true, value: {} }}, None => {name} {{ some: false, value: unsafe {{ ::std::mem::zeroed() }} }} }}",
							self.lower(inner, "v")
						);
					}
				};
				format!("match {e} {{ Some(v) => {}, None => {none} }}", self.lower(inner, "v"))
			}
			Type::Box(inner) => self.lower(inner, &format!("*{e}")),
			Type::Result(ok, err) => {
				let name = self.abi.result(ok, err);
				let field = |ty: &Type, name: &str, v: Option<&str>| match (ty, v) {
					(Type::Unit, _) => String::new(),
					(ty, Some(v)) => format!(", {name}: {}", self.lower(ty, v)),
					(_, None) => format!(", {name}: unsafe {{ ::std::mem::zeroed() }}"),
				};
				format!(
					"match {e} {{ Ok(v) => {name} {{ ok: true{}{} }}, Err(v) => {name} {{ ok: false{}{} }} }}",
					field(ok, "value", Some("v")),
					field(err, "error", None),
					field(ok, "value", None),
					field(err, "error", Some("v")),
				)
			}
			Type::Arc(inner) => {
				let Type::Object(i) = **inner else {
					unreachable!("an Arc is of an object")
				};
				format!("rt::Object::<{}>::of_arc({e})", self.object_path(i))
			}
			Type::Ref(_, inner) => match &**inner {
				Type::Str | Type::Slice | Type::Path => self.lower(inner, e),
				Type::Object(i) if self.lends => {
					let lent = match self.abi.api.objects[*i].send {
						true => "lent",
						false => "lent_unsent",
					};
					format!("rt::Object::<{}>::{lent}({e}, lender)", self.object_path(*i))
				}
				// A handle in the clone is a new handle, and a slice's clone a `Vec`.
				inner => self.lower(inner, &format!("::std::borrow::ToOwned::to_owned({e})")),
			},
			Type::Record(i) => format!("lower_{}({e})", self.abi.record(*i)),
			Type::Enum(i) => format!("lower_{}({e})", self.abi.enumeration(*i)),
			Type::Object(i) if let Some(held) = self.abi.api.objects[*i].opaque => match held {
				Held::Arc => format!("rt::Object::new(rt::Opaque::new({e}))"),
				Held::Value => format!("rt::Object::new(rt::Owned::new({e}))"),
			},
			Type::Object(i) if self.holding.get() => {
				let holding = match self.abi.api.objects[*i].send {
					true => "holding",
					false => "holding_unsent",
				};
				format!("rt::Object::{holding}({e}, Some(a_self_loan.loan()))")
			}
			Type::Object(i) => self.new_object(*i, e),
			Type::Callback(..) | Type::Closure(..) => unreachable!("a callback is never returned"),
			Type::Waker => format!("rt::Waker::lower({e})"),
			Type::Payload => format!("payload_out({e})"),
			Type::Future | Type::PayloadFuture(_) | Type::ValueFuture(_) | Type::Reader | Type::Jni(_) => {
				unreachable!("{ty:?} is never returned")
			}
			Type::Range(_) => format!("rt::Range::lower({e})"),
			Type::Bound(_) => format!("rt::Bound::lower({e})"),
			Type::Bounds(_) => format!("rt::Bounds::lower({e})"),
			Type::Tuple(elements) => {
				let names: Vec<String> = (0..elements.len()).map(|n| format!("t{n},")).collect();
				let fields: Vec<String> = (elements.iter().enumerate())
					.map(|(n, ty)| format!("_{n}: {}", self.lower(ty, &format!("t{n}"))))
					.collect();
				format!(
					"match {e} {{ ({}) => {} {{ {} }} }}",
					names.concat(),
					self.abi.tuple(elements),
					fields.join(", ")
				)
			}
		}
	}

	/// What frees the parts of the C value `e` that Rust allocated, if any.
	fn free(&self, ty: &Type, e: &str) -> Option<String> {
		match ty {
			_ if Abi::is_buf(ty) => Some(format!("unsafe {{ {e}.free() }};")),
			Type::List(_, inner) => {
				let each = self.free(inner, "c").unwrap_or_default();
				Some(format!(
					"unsafe {{ {e}.free(\"{}\", |c| {{ let _ = c; {each} }}) }};",
					crate::abi::join(&self.abi.list(inner), "free")
				))
			}
			Type::Option(inner) => match inner.base() {
				base if Abi::is_buf(base) => Some(format!("unsafe {{ {e}.free() }};")),
				// A null handle or array frees nothing.
				Type::Object(_) | Type::List(..) => self.free(inner, e),
				_ => self
					.free(inner, &format!("{e}.value"))
					.map(|free| format!("if {e}.some {{ {free} }}")),
			},
			Type::Box(inner) => self.free(inner, e),
			Type::Arc(inner) => self.free(inner, e),
			Type::Result(ok, err) => {
				let ok = self.free(ok, &format!("{e}.value"));
				let err = self.free(err, &format!("{e}.error"));
				(ok.is_some() || err.is_some()).then(|| {
					format!(
						"if {e}.ok {{ {} }} else {{ {} }}",
						ok.unwrap_or_default(),
						err.unwrap_or_default()
					)
				})
			}
			Type::Tuple(elements) => {
				let frees: Vec<String> = (elements.iter().enumerate())
					.filter_map(|(n, ty)| self.free(ty, &format!("{e}._{n}")))
					.collect();
				(!frees.is_empty()).then(|| frees.join(" "))
			}
			Type::Object(i) => Some(format!(
				"unsafe {{ rt::Object::<{}>::free({e}) }};",
				self.object_path(*i)
			)),
			Type::Record(i) if self.abi.owns(ty) => Some(format!("free_{}({e});", self.abi.record(*i))),
			Type::Enum(i) if self.abi.owns(ty) => Some(format!("free_{}({e});", self.abi.enumeration(*i))),
			_ => None,
		}
	}

	fn lib(&mut self) {
		let api = self.abi.api;
		self.line(format!(
			"//! Generated by rust2-ffi: the C ABI of the pub API of {}. Do not edit.\n",
			self.packages
		));
		self.line("#![allow(non_camel_case_types, non_snake_case, reason = \"the C names\")]");
		self.line("#![allow(unused_unsafe, reason = \"every conversion is in its own block\")]");
		self.line("#![allow(unused_parens, reason = \"each element is lifted from `(*c)`\")]");
		self.line("#![allow(clippy::all, reason = \"generated\")]");
		self.line("#![allow(dead_code, reason = \"the runtime serves every API\")]");
		self.line("#![allow(deprecated, reason = \"a deprecated item is still the API's\")]");
		self.line("#![allow(unused_mut, reason = \"a borrow is declared alike for every method\")]");
		self.line("#![allow(unreachable_code, reason = \"a call returning an uninhabited type never returns\")]\n");
		self.line("use rust2_std as rt;\n");
		self.line("#[cfg(feature = \"kotlin\")]\nmod jni;\n");
		self.line("#[cfg(feature = \"python\")]\nmod python;\n");
		if self.web {
			self.line("#[cfg(all(feature = \"web\", target_arch = \"wasm32\"))]\nmod web;\n");
		}
		match self.node {
			true => self.line("#[cfg(feature = \"node\")]\nmod node;\n"),
			false => self.line(
				"#[cfg(feature = \"node\")]\ncompile_error!(\"the node feature needs a 64-bit little-endian target, which this API serves none of\");\n",
			),
		}
		// The facade may export nothing, which cargo would call unused.
		self.line(format!("use {} as _;\n", self.dependency));
		// The log the runtime's abort writes to on Android, linked here rather than in the
		// runtime's crate, so rustc lists it after every dependency's native libraries.
		self.line("#[cfg(target_os = \"android\")]\n#[link(name = \"log\")]\nunsafe extern \"C\" {}\n");

		let p = self.abi.prefix.clone();
		self.line(format!(
			"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {p}_buf_free(buf: rt::Buf) {{\n\tunsafe {{ buf.free() }}\n}}\n"
		));
		self.line(format!(
			"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {p}_buf_copy(view: rt::Buf) -> rt::Buf {{\n\trt::Buf::vec(unsafe {{ view.bytes(\"{p}_buf_copy\") }}.to_vec())\n}}\n"
		));
		self.line(format!(
			"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {p}_buf_clone(buf: rt::Buf) -> rt::Buf {{\n\tunsafe {{ buf.share(\"{p}_buf_clone\") }}\n}}\n"
		));
		self.line(format!(
			"{C_ONLY}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {p}_buf_as_ref(buf: rt::Buf) -> rt::Ref {{\n\tunsafe {{ buf.lend(\"{p}_buf_as_ref\") }}\n}}\n"
		));
		self.line(format!(
			"{C_ONLY}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {p}_str_as_ref(buf: rt::Buf) -> rt::StrRef {{\n\tunsafe {{ buf.lend_str(\"{p}_str_as_ref\") }}\n}}\n"
		));
		self.line(format!(
			"{C_ONLY}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {p}_ref_bytes(borrowed: rt::Ref, status: *mut i32) -> rt::Buf {{\n\tlet w = \"{p}_ref_bytes\";\n\tmatch unsafe {{ rt::ref_bytes(borrowed, w) }} {{\n\t\tOk(copy) => copy,\n\t\tErr(s) => unsafe {{ rt::failed(status, s, w) }},\n\t}}\n}}\n"
		));
		self.line(format!(
			"#[unsafe(no_mangle)]\npub extern \"C\" fn {p}_contract() -> u64 {{\n\t0x{:016x}\n}}\n",
			self.contract
		));
		self.line(format!(
			"#[unsafe(no_mangle)]\npub extern \"C\" fn {p}_std_abi() -> u32 {{\n\trt::ABI\n}}\n"
		));
		// Its index among the targets the header serves, by which a binding checks a call of
		// an item only some have before making it.
		for (i, target) in api.targets.iter().enumerate() {
			self.line(format!("#[cfg({CFG} = {target:?})]\nconst TARGET: u32 = {i};\n"));
		}
		self.line(format!(
			"#[unsafe(no_mangle)]\npub extern \"C\" fn {p}_target() -> u32 {{\n\tTARGET\n}}\n"
		));
		// Whether each leaf is one in this build, which a binding reads before it makes a leaf
		// call.
		let proven: Vec<String> = (provens(api).iter())
			.map(|(proven, p)| {
				let debug = match p.debug_assertions {
					true => "debug_assertions",
					false => "not(debug_assertions)",
				};
				format!("all({PROVEN} = {proven:?}, panic = {:?}, {debug})", p.panic)
			})
			.collect();
		self.line(format!(
			"/// Whether the leaves the export proved are the bodies this build runs: its build script\n/// found the check's profile, and the crate compiles with the check's panic strategy, which\n/// a build script cannot see, and debug assertions, which `RUSTFLAGS` may turn on or off.\npub(crate) const PROVEN: bool = cfg!(any({}));\n",
			proven.join(", ")
		));
		self.line(format!(
			"#[unsafe(no_mangle)]\npub extern \"C\" fn {p}_status_message(status: i32) -> *const ::std::ffi::c_char {{\n\trt::Status::text(status).as_ptr()\n}}\n\n#[unsafe(no_mangle)]\npub extern \"C\" fn {p}_status_holder() -> *const ::std::ffi::c_char {{\n\trt::status_holder_ptr()\n}}\n"
		));

		// Go's and Kotlin's, which the header leaves out, as `_drop_signal`.
		self.line(format!(
			"#[unsafe(no_mangle)]\npub extern \"C\" fn {p}_close_drain(handle: *const ::std::ffi::c_void) -> bool {{\n\trt::close_drain(handle)\n}}\n"
		));
		if api.unsent() {
			self.line(format!(
				"#[unsafe(no_mangle)]\npub extern \"C\" fn {p}_thread_drain() {{\n\trt::Thread::drain_here()\n}}\n"
			));
			self.line(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {p}_thread_wake(wake: rt::Waker) {{\n\t// SAFETY: the binding hands over a waker it no longer uses, whose functions may be called from any thread.\n\tlet wake = unsafe {{ wake.lift() }};\n\trt::Thread::wake_here(::std::sync::Arc::new(move || wake.wake_by_ref()))\n}}\n"
			));
		}

		self.line(
			"/// `<prefix>_payload`: what a future C implements produced, which Rust only holds and hands back.\n#[repr(C)]\n#[derive(Clone, Copy)]\npub struct Payload {\n\tpub data: *mut ::std::ffi::c_void,\n\tpub free: Option<unsafe extern \"C\" fn(*mut ::std::ffi::c_void)>,\n\tpub tag: *const ::std::ffi::c_void,\n}\n\n/// `<prefix>_payload_future`: a future C implements of a payload.\n#[repr(C)]\n#[derive(Clone, Copy)]\npub struct PayloadFuture {\n\tpub poll: Option<unsafe extern \"C\" fn(*mut ::std::ffi::c_void, rt::Waker, *mut Payload) -> bool>,\n\tpub free: Option<unsafe extern \"C\" fn(*mut ::std::ffi::c_void)>,\n\tpub data: *mut ::std::ffi::c_void,\n}\n",
		);
		if api.payloads() {
			self.line(
				"/// A payload C handed over, with its producer's tag.\nstruct Held {\n\tkept: rt::Kept,\n\ttag: *const ::std::ffi::c_void,\n}\n\n// SAFETY: Rust only hands the tag back, never reading through it.\nunsafe impl Send for Held {}\n// SAFETY: as above.\nunsafe impl Sync for Held {}\n\n/// The payload C handed over, held as the output a type parameter leaves free.\nfn payload_in(payload: Payload) -> ::std::boxed::Box<dyn ::std::any::Any + Send + Sync> {\n\t// SAFETY: C hands over the payload, whose `free` releases its data once, from any thread.\n\tlet kept = unsafe { rt::Kept::new(payload.data, payload.free) };\n\t::std::boxed::Box::new(Held { kept, tag: payload.tag })\n}\n\n\
				/// The payload handed back to C, which then owns it.\nfn payload_out(payload: ::std::boxed::Box<dyn ::std::any::Any + Send + Sync>) -> Payload {\n\tlet Ok(held) = payload.downcast::<Held>() else {\n\t\tunreachable!(\"only a payload C handed over stands for an output a type parameter leaves free\")\n\t};\n\tlet (data, free) = held.kept.into_parts();\n\tPayload { data, free, tag: held.tag }\n}\n"
			);
			let from = format!("{p}_payload_future_from");
			self.line(format!(
				r#"// A payload future polling `future`, whose own data becomes the payload once it is ready,
// released through its free and tagged with its poll: for a binding whose future holds its
// own outcome, which only the runtime that polls it can read.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {from}(future: rt::ForeignFuture) -> PayloadFuture {{
	/// The future, and whether a ready poll handed its data over as the payload.
	struct From {{
		future: rt::ForeignFuture,
		handed: bool,
	}}
	unsafe extern "C" fn poll(data: *mut ::std::ffi::c_void, waker: rt::Waker, out: *mut Payload) -> bool {{
		// SAFETY: `data` is the boxed future, which Rust polls one poll at a time.
		let from = unsafe {{ &mut *data.cast::<From>() }};
		// Its data is the payload's once handed over, which may be released already.
		if from.handed {{
			rt::fail({from:?}, "a future polled after it was ready");
		}}
		let poll = from.future.poll.unwrap_or_else(|| rt::fail({from:?}, "a future's poll is null"));
		// SAFETY: the foreign future's contract, which hands the waker to the binding.
		let ready = unsafe {{ poll(from.future.data, waker) }};
		if ready {{
			from.handed = true;
			let tag = poll as *const ::std::ffi::c_void;
			// SAFETY: a ready poll writes the payload Rust reads, which now owns the data.
			unsafe {{ out.write(Payload {{ data: from.future.data, free: from.future.free, tag }}) }};
		}}
		ready
	}}
	unsafe extern "C" fn free(data: *mut ::std::ffi::c_void) {{
		// SAFETY: Rust frees the boxed future once.
		let from = unsafe {{ ::std::boxed::Box::from_raw(data.cast::<From>()) }};
		// Once handed over, the data is the payload's, which its own release frees.
		if let (false, Some(free)) = (from.handed, from.future.free) {{
			// SAFETY: the foreign future's contract: it is freed once.
			unsafe {{ free(from.future.data) }};
		}}
	}}
	if future.poll.is_none() {{
		rt::fail({from:?}, "a future's poll is null");
	}}
	PayloadFuture {{
		poll: Some(poll),
		free: Some(free),
		data: ::std::boxed::Box::into_raw(::std::boxed::Box::new(From {{ future, handed: false }})).cast(),
	}}
}}
"#
			));
		}

		for (name, ty) in &self.abi.ranges {
			let (kind, int) = match ty {
				Type::Range(int) => ("Range", int),
				Type::Bound(int) => ("Bound", int),
				Type::Bounds(int) => ("Bounds", int),
				other => unreachable!("{other:?} is no range"),
			};
			self.line(format!("pub type {name} = rt::{kind}<{}>;\n", int.rust()));
		}
		for (name, elem) in &self.abi.lists.clone() {
			let stem = crate::abi::stem(name);
			let c = rs(&self.abi.ty(elem));
			self.line(format!("pub type {name} = rt::List<{c}>;\n"));
			self.on = self.abi.on(elem);
			let free = self
				.free(&Type::List(Collection::Vec, Box::new(elem.clone())), "this")
				.expect("an array is freed");
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_free(this: {name}) {{\n\t{free}\n}}\n"
			));
		}
		for (name, n) in &self.abi.arrays {
			self.line(format!(
				"#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {name} {{\n\tpub items: [u8; {n}],\n}}\n"
			));
		}
		for (name, elements) in &self.abi.tuples.clone() {
			let fields: String = (elements.iter().enumerate())
				.map(|(n, ty)| format!("\tpub _{n}: {},\n", rs(&self.abi.ty(ty))))
				.collect();
			self.line(format!(
				"#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {name} {{\n{fields}}}\n"
			));
		}
		for (name, (ok, err)) in &self.abi.results.clone() {
			let fields: String = [(ok, "value"), (err, "error")]
				.into_iter()
				.filter(|(ty, _)| **ty != Type::Unit)
				.map(|(ty, field)| format!("\tpub {field}: {},\n", rs(&self.abi.ty(ty))))
				.collect();
			self.line(format!(
				"#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {name} {{\n\tpub ok: bool,\n{fields}}}\n"
			));
		}
		for (name, inner) in &self.abi.options.clone() {
			let value = rs(&self.abi.ty(inner));
			self.line(format!(
				"#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {name} {{\n\tpub some: bool,\n\tpub value: {value},\n}}\n"
			));
		}
		// Each future C implements of a value: its slot, opaque, as only its setters, which
		// name the Rust value, touch it, and the struct C passes.
		for stem in self.abi.outputs.keys() {
			let slot = Abi::output_slot(stem);
			let future = Abi::output_future(stem);
			self.line(format!(
				"/// The slot a poll of `{future}` sets its output in: an `rt::Slot`.\n#[repr(C)]\npub struct {slot} {{\n\t_slot: [u8; 0],\n}}\n"
			));
			self.line(format!(
				"#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {future} {{\n\tpub poll: Option<unsafe extern \"C\" fn(*mut ::std::ffi::c_void, rt::Waker, *mut {slot}) -> bool>,\n\tpub free: Option<unsafe extern \"C\" fn(*mut ::std::ffi::c_void)>,\n\tpub data: *mut ::std::ffi::c_void,\n}}\n"
			));
		}
		for i in 0..api.records.len() {
			self.record(i);
		}
		for i in 0..api.enums.len() {
			self.enumeration(i);
		}
		for i in 0..api.callbacks.len() {
			self.callback(i);
		}
		for (i, object) in api.objects.iter().enumerate() {
			self.on = object.on;
			let name = self.abi.object(i);
			let stem = crate::abi::stem(&name);
			let path = self.object_path(i);
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_free(this: *const ::std::ffi::c_void) {{\n\tunsafe {{ rt::Object::<{path}>::free(this) }}\n}}\n"
			));
			// `_drop_signal`, Go's and Kotlin's, which the header leaves out, calls `commit`
			// with `data`, if any, once the drop can no longer fail, before the value's `Drop`.
			// A value that is not `Send` drops on its home, if it has one elsewhere.
			if self.abi.checked[i] {
				let away = match object.send {
					true => String::new(),
					false => {
						let params = ["this", "status", "commit", "data"].map(String::from);
						away(
							&format!("{stem}_drop_signal"),
							&params,
							&[owner(&path, "this")],
							Some(&self.unwind),
						)
					}
				};
				self.export(format!(
					"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_drop(this: *const ::std::ffi::c_void, status: *mut i32) {{\n\tunsafe {{ {stem}_drop_signal(this, status, None, ::std::ptr::null_mut()) }}\n}}\n"
				));
				self.export(format!(
					"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_drop_signal(this: *const ::std::ffi::c_void, status: *mut i32, commit: Option<unsafe extern \"C\" fn(*mut ::std::ffi::c_void)>, data: *mut ::std::ffi::c_void) {{\n\tlet w = \"{stem}_drop\";\n\t{away}let commit = commit.map(|commit| move || unsafe {{ commit(data) }});\n\tif let Err(s) = unsafe {{ rt::Object::<{path}>::close(this, w, commit) }} {{\n\t\tunsafe {{ rt::failed::<()>(status, s, w) }}\n\t}}\n}}\n"
				));
			}
			if object.shared {
				self.export(format!(
					"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_borrowed(this: *const ::std::ffi::c_void) -> bool {{\n\tunsafe {{ rt::Object::<{path}>::borrowed(this, \"{stem}_borrowed\") }}\n}}\n"
				));
			}
			let borrow = self.shared(i);
			// Each borrows its handles shared, which fails only as a call can, and takes a
			// `status` for it, as every call taking a handle does. One no export can misuse is
			// borrowed uncounted, which never fails.
			self.checking.set(true);
			let borrowing = |e: &str| match self.abi.checked[i] {
				true => self.checked(&format!("unsafe {{ rt::Object::<{path}>::{borrow}({e}, w) }}")),
				false => format!("unsafe {{ rt::Object::<{path}>::peek({e}, w) }}"),
			};
			let borrowing: Vec<String> = ["this", "a", "b"].into_iter().map(borrowing).collect();
			self.checking.set(false);
			self.traits(i, object.traits, &borrowing);
			let owner = Ty::Handle {
				name: name.clone(),
				constant: false,
			};
			for method in &object.methods {
				self.function(method, Some((&owner, Type::Object(i))));
			}
		}
		for function in &api.functions {
			self.function(function, None);
		}
		for output in self.abi.outputs.clone().values() {
			self.setters(output);
		}
		if !self.variants.is_empty() {
			let variants = crate::c::indent(&std::mem::take(&mut self.variants));
			self.line(format!(
				"/// Which variant each object that is an enum holds, for the Python glue, which raises an\n/// error's own subclass by it.\n#[cfg(feature = \"python\")]\npub(crate) mod variant {{\n\tuse super::*;\n\n{variants}}}\n"
			));
		}
	}

	/// The Rust type a future of `output` produces.
	fn output_rust(&self, output: &FutureOutput) -> String {
		match &output.err {
			Some(err) => format!("::std::result::Result<{}, {}>", self.rust(&output.ok), self.rust(err)),
			None => self.rust(&output.ok),
		}
	}

	/// The setters of the slot of a future of `output`, each lifting what C hands it as a
	/// function lifts a parameter taken by value, checks and all.
	fn setters(&mut self, output: &FutureOutput) {
		let mut setters = vec![(
			self.abi.slot_set(output),
			&output.ok,
			output.err.is_some().then_some("Ok"),
		)];
		setters.extend(
			self.abi
				.slot_fail(output)
				.map(|sig| (sig, output.err.as_ref().expect("a failing slot's error"), Some("Err"))),
		);
		for (sig, value, wrap) in setters {
			let mut function = Function::bare(&sig.name);
			function.on = self.abi.output_on(output);
			// The value outlives the setter in the call's future, so a handle an exclusive
			// lend returned fails its check, rather than giving the lend back as it returns.
			function.ties = true;
			if *value != Type::Unit {
				function.params.push(crate::ir::Param {
					name: sig.params[1].0.clone(),
					ty: value.clone(),
					interned: false,
				});
			}
			let on = std::mem::replace(&mut self.on, function.on);
			let rust = self.output_rust(output);
			self.function_as(
				&function,
				None,
				Some(Setter {
					sig,
					output: rust,
					wrap,
				}),
				None,
			);
			self.on = on;
		}
	}

	/// The functions object `i`'s std traits export, borrowing its handles `this`, `a`,
	/// and `b` as `borrow` does, each taking a `status` to write a failed borrow to: and for
	/// an object a `std_ref` borrows, each taking `&self` again as `<name>_ref`, taking
	/// `std_ref`s, so a borrow a `_ref` function returned is cloned, compared, or printed as
	/// Rust's `&T` is.
	fn traits(&mut self, i: usize, traits: Traits, borrow: &[String]) {
		let status = Some("status");
		let name = self.abi.object(i);
		let stem = crate::abi::stem(&name);
		let holder = self.object_path(i);
		let path = self.rust(&Type::Object(i));
		let send = self.abi.api.objects[i].send;
		let handle = "*const ::std::ffi::c_void";
		let [this, a, b] = borrow else {
			unreachable!("three handles")
		};
		// Through the borrow, then its `rt::Unsent` if it is not `Send`.
		let deref = match send {
			true => "&*",
			false => "&**",
		};
		let param = status.map(|s| format!(", {s}: *mut i32")).unwrap_or_default();
		// Each runs on the home of its first handle's value, if that is elsewhere.
		// `unwind` names the body of an exported C function, which a crate helper has none of.
		let away_by = |function: &str, handles: &[&str], unwind: Option<&str>| {
			if send {
				return String::new();
			}
			let mut params: Vec<String> = handles.iter().map(|h| format!("{h}: {handle}")).collect();
			params.extend(status.map(|s| format!("{s}: *mut i32")));
			let homes: Vec<String> = handles.iter().map(|h| owner(&holder, h)).collect();
			away(function, &params, &homes, unwind)
		};
		let unwind = self.unwind.clone();
		let away = |function: &str, handles: &[&str]| away_by(function, handles, Some(&unwind));
		// A refable object is `Send`, so its `_ref` forms run where they are called.
		let used = match self.abi.api.objects[i].sync {
			true => "used",
			false => "used_local",
		};
		let refs = (self.abi.refable(i))
			.then(|| ["this", "a", "b"].map(|r| format!("unsafe {{ rt::Object::<{holder}>::{used}({r}, w) }}?")));
		let forms = std::iter::once(("", handle, [this.clone(), a.clone(), b.clone()]))
			.chain(refs.map(|refs| ("_ref", "rt::Ref", refs)));
		for (twin, taken, [this, a, b]) in forms {
			self.c_only = !twin.is_empty();
			if traits.clone {
				let clone = format!("<{path} as ::std::clone::Clone>::clone({deref}this)");
				// A clone of a value holding an exclusive lend shares it, as Rust's clones of a
				// borrowing value share their borrow.
				let clone = match (self.abi.held[i], send) {
					(true, true) => format!("rt::Object::holding({clone}, this.loan())"),
					(true, false) => format!("rt::Object::holding_unsent({clone}, this.loan())"),
					(false, _) => self.new_object(i, &clone),
				};
				let body = wrap(status, handle, &format!("let this = {this};\n\t{clone}"));
				let f = format!("{stem}_clone{twin}");
				let away = away(&f, &["this"]);
				self.export(format!(
					"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {f}(this: {taken}{param}) -> {handle} {{\n\tlet w = \"{f}\";\n\t{away}{body}\n}}\n"
				));
			}
			if traits.eq {
				let body = wrap(
					status,
					"bool",
					&format!(
						"let a = {a};\n\tlet b = {b};\n\t<{path} as ::std::cmp::PartialEq>::eq({deref}a, {deref}b)"
					),
				);
				let f = format!("{stem}_eq{twin}");
				let away = away(&f, &["a", "b"]);
				self.export(format!(
					"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {f}(a: {taken}, b: {taken}{param}) -> bool {{\n\tlet w = \"{f}\";\n\t{away}{body}\n}}\n"
				));
			}
			if traits.hash {
				let body = wrap(
					status,
					"u64",
					&format!("let this = {this};\n\trt::hash::<{path}>({deref}this)"),
				);
				let f = format!("{stem}_hash{twin}");
				let away = away(&f, &["this"]);
				self.export(format!(
					"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {f}(this: {taken}{param}) -> u64 {{\n\tlet w = \"{f}\";\n\t{away}{body}\n}}\n"
				));
			}
			// Each comparison is the runtime's of the same name, which encodes Rust's `Ordering`.
			for (_, suffix) in crate::c::comparisons(traits.ord) {
				let body = wrap(
					status,
					"i8",
					&format!("let a = {a};\n\tlet b = {b};\n\trt::{suffix}::<{path}>({deref}a, {deref}b)"),
				);
				let f = format!("{stem}_{suffix}{twin}");
				let away = away(&f, &["a", "b"]);
				self.export(format!(
					"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {f}(a: {taken}, b: {taken}{param}) -> i8 {{\n\tlet w = \"{f}\";\n\t{away}{body}\n}}\n"
				));
			}
			if traits.display {
				let body = wrap(
					status,
					"rt::Buf",
					&format!("let this = {this};\n\trt::Buf::string(::std::string::ToString::to_string({deref}this))"),
				);
				let f = format!("{stem}_to_string{twin}");
				let away = away(&f, &["this"]);
				self.export(format!(
					"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {f}(this: {taken}{param}) -> rt::Buf {{\n\tlet w = \"{f}\";\n\t{away}{body}\n}}\n"
				));
			}
			if traits.debug {
				let body = wrap(
					status,
					"rt::Buf",
					&format!("let this = {this};\n\trt::Buf::string(format!(\"{{:?}}\", {deref}this))"),
				);
				let f = format!("{stem}_debug{twin}");
				let away = away(&f, &["this"]);
				self.export(format!(
					"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {f}(this: {taken}{param}) -> rt::Buf {{\n\tlet w = \"{f}\";\n\t{away}{body}\n}}\n"
				));
			}
		}
		self.c_only = false;
		let variants = &self.abi.api.objects[i].variants;
		if !variants.is_empty() {
			// Each variant by its index plus one, or `0` for one the export knows no name of,
			// as a `#[non_exhaustive]` enum's own crate may add.
			let arms: String = (variants.iter().enumerate())
				.map(|(n, v)| format!("{}\n\t\tT::{} {{ .. }} => {},", self.arm(v.on), ident(&v.name), n + 1))
				.collect();
			let body = wrap(
				status,
				"u32",
				&format!("let this = {this};\n\tmatch {deref}this {{{arms}\n\t\t_ => 0,\n\t}}"),
			);
			let away = away_by(&name, &["this"], None);
			let function = format!(
				"#[allow(unreachable_patterns, reason = \"an exhaustive enum's wildcard\")]\npub(crate) unsafe fn {name}(this: {handle}{param}) -> u32 {{\n\ttype T = {path};\n\tlet w = \"{name}_variant\";\n\t{away}{body}\n}}\n"
			);
			let function = match self.cfg(self.on) {
				None => function,
				Some(cfg) => format!(
					"#[cfg({cfg})]\n{function}#[cfg(not({cfg}))]\n#[allow(unused_variables, reason = \"a call fails before reading any\")]\npub(crate) unsafe fn {name}(this: {handle}{param}) -> u32 {{\n\trt::fail(\"{name}_variant\", \"it is not on this library's target\")\n}}\n"
				),
			};
			self.variants.push_str(&function);
			self.variants.push('\n');
		}
		if traits.default {
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_default() -> {handle} {{\n\t{}\n}}\n",
				self.new_object(i, &format!("<{path} as ::std::default::Default>::default()"))
			));
			if !send {
				self.export(homed(&format!("{stem}_default"), &[], handle, &[], &self.unwind));
			}
		}
	}

	/// The functions every value type has: its std traits, read through a pointer, and
	/// `free`.
	fn value_traits(&mut self, name: &str, path: &str, ty: &Type, traits: Traits) {
		let stem = crate::abi::stem(name);
		// One holding a handle takes a `status`, as every call taking one does, which only a
		// checked handle's lift writes.
		let status = self.abi.value_status(ty).then_some("status");
		self.checking.set(status.is_some());
		let lift = self.lift(ty, "unsafe { *this }", "false");
		let lift_a = self.lift(ty, "unsafe { *a }", "false");
		let lift_b = self.lift(ty, "unsafe { *b }", "false");
		self.checking.set(false);
		let param = status.map(|s| format!(", {s}: *mut i32")).unwrap_or_default();
		let c = rs(&self.abi.ty(ty));
		// Each runs on the home of the first value that is not `Send` its values hold, if
		// that is elsewhere, as any other call taking them does.
		let home = |h: &str| self.home(ty, &format!("unsafe {{ *{h} }}"));
		let (this, a, b) = (home("this"), home("a"), home("b"));
		let unwind = self.unwind.clone();
		let away = |function: &str, handles: &[&str]| {
			let homes: Vec<String> = (handles.iter())
				.filter_map(|h| match *h {
					"this" => this.clone(),
					"a" => a.clone(),
					_ => b.clone(),
				})
				.collect();
			let mut params: Vec<String> = handles.iter().map(|h| format!("{h}: *const {c}")).collect();
			params.extend(status.map(|s| format!("{s}: *mut i32")));
			away(function, &params, &homes, Some(&unwind))
		};
		if traits.eq {
			let body = wrap(
				status,
				"bool",
				&format!("<{path} as ::std::cmp::PartialEq>::eq(&{lift_a}, &{lift_b})"),
			);
			let away = away(&format!("{stem}_eq"), &["a", "b"]);
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_eq(a: *const {c}, b: *const {c}{param}) -> bool {{\n\tlet w = \"{stem}_eq\";\n\t{away}{body}\n}}\n"
			));
		}
		if traits.hash {
			let body = wrap(status, "u64", &format!("rt::hash::<{path}>(&{lift})"));
			let away = away(&format!("{stem}_hash"), &["this"]);
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_hash(this: *const {c}{param}) -> u64 {{\n\tlet w = \"{stem}_hash\";\n\t{away}{body}\n}}\n"
			));
		}
		for (_, suffix) in crate::c::comparisons(traits.ord) {
			let body = wrap(status, "i8", &format!("rt::{suffix}::<{path}>(&{lift_a}, &{lift_b})"));
			let away = away(&format!("{stem}_{suffix}"), &["a", "b"]);
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_{suffix}(a: *const {c}, b: *const {c}{param}) -> i8 {{\n\tlet w = \"{stem}_{suffix}\";\n\t{away}{body}\n}}\n"
			));
		}
		if traits.display {
			let body = wrap(
				status,
				"rt::Buf",
				&format!("rt::Buf::string(::std::string::ToString::to_string(&{lift}))"),
			);
			let away = away(&format!("{stem}_to_string"), &["this"]);
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_to_string(this: *const {c}{param}) -> rt::Buf {{\n\tlet w = \"{stem}_to_string\";\n\t{away}{body}\n}}\n"
			));
		}
		if traits.debug {
			let body = wrap(
				status,
				"rt::Buf",
				&format!("rt::Buf::string(format!(\"{{:?}}\", &{lift}))"),
			);
			let away = away(&format!("{stem}_debug"), &["this"]);
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_debug(this: *const {c}{param}) -> rt::Buf {{\n\tlet w = \"{stem}_debug\";\n\t{away}{body}\n}}\n"
			));
		}
		if traits.default {
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_default() -> {c} {{\n\t{}\n}}\n",
				self.lower(ty, &format!("<{path} as ::std::default::Default>::default()"))
			));
			if self.abi.unsent(ty) {
				self.export(homed(&format!("{stem}_default"), &[], &c, &[], &self.unwind));
			}
		}
		// An opaque value is `Copy`, with nothing to free.
		let opaque = matches!(ty, Type::Record(i) if self.abi.api.records[*i].opaque.is_some());
		if !matches!(self.abi.ty(ty), Ty::Enum(_)) && !opaque {
			let free = self.free(ty, "unsafe { this.read() }").unwrap_or_default();
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_free(this: *mut {c}) {{\n\tif this.is_null() {{\n\t\treturn;\n\t}}\n\t{free}\n}}\n"
			));
		}
	}

	fn record(&mut self, i: usize) {
		let record = &self.abi.api.records[i];
		self.on = record.on;
		let name = self.abi.record(i);
		let path = self.rust(&Type::Record(i));
		let ty = Type::Record(i);
		if let Some(opaque) = record.opaque {
			self.opaque(i, &opaque);
			return;
		}
		let mut fields = String::new();
		for (n, field) in record.fields.iter().enumerate() {
			let _ = writeln!(fields, "\tpub f{n}: {},", rs(&self.abi.ty(&field.ty)));
		}
		self.line(format!(
			"#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {name} {{\n{fields}}}\n"
		));
		// One holding a handle returns a failed check of it.
		let checks = self.checks(&ty);
		self.checking.set(checks);
		let lifted: Vec<String> = record
			.fields
			.iter()
			.enumerate()
			.map(|(n, f)| self.lift(&f.ty, &format!("c.f{n}"), "take"))
			.collect();
		self.checking.set(false);
		let build = match record.tuple {
			true => format!("{path}({})", lifted.join(", ")),
			false => {
				let fields: Vec<String> = record
					.fields
					.iter()
					.zip(&lifted)
					.map(|(f, l)| format!("{}: {l}", ident(&f.name)))
					.collect();
				format!("{path} {{ {} }}", fields.join(", "))
			}
		};
		let (ret, build) = match checks {
			true => (
				format!("::std::result::Result<{path}, rt::Status>"),
				format!("Ok({build})"),
			),
			false => (path.clone(), build),
		};
		self.item(format!(
			"fn lift_{name}(c: &{name}, w: &str, take: bool) -> {ret} {{\n\tlet _ = (w, take);\n\t{build}\n}}\n"
		));
		let bindings: Vec<String> = (0..record.fields.len()).map(|n| format!("f{n}")).collect();
		let pattern = match record.tuple {
			true => format!("{path}({})", bindings.join(", ")),
			false => {
				let fields: Vec<String> = record
					.fields
					.iter()
					.zip(&bindings)
					// A field named as its binding is, `f0`, takes the shorthand, which
					// the lint would ask for.
					.map(|(f, b)| match f.name == *b {
						true => b.clone(),
						false => format!("{}: {b}", ident(&f.name)),
					})
					.collect();
				format!("{path} {{ {} }}", fields.join(", "))
			}
		};
		let lowered: Vec<String> = record
			.fields
			.iter()
			.enumerate()
			.map(|(n, f)| format!("f{n}: {}", self.lower(&f.ty, &format!("f{n}"))))
			.collect();
		self.item(format!(
			"fn lower_{name}(v: {path}) -> {name} {{\n\tlet {pattern} = v;\n\t{name} {{ {} }}\n}}\n",
			lowered.join(", ")
		));
		if self.abi.owns(&ty) {
			let frees: Vec<String> = record
				.fields
				.iter()
				.enumerate()
				.filter_map(|(n, f)| self.free(&f.ty, &format!("c.f{n}")))
				.collect();
			self.item(format!("fn free_{name}(c: {name}) {{\n\t{}\n}}\n", frees.join("\n\t")));
		}
		if self.takes_bufs(&ty, &mut Vec::new()) {
			let releases: Vec<String> = (record.fields.iter().enumerate())
				.filter_map(|(n, f)| self.release(&f.ty, &format!("c.f{n}")))
				.collect();
			self.item(format!(
				"fn release_{name}(c: &{name}) {{\n\t{}\n}}\n",
				releases.join("\n\t")
			));
		}
		if self.abi.unsent(&ty) {
			let homes: Vec<String> = (record.fields.iter().enumerate())
				.filter_map(|(n, f)| self.home(&f.ty, &format!("c.f{n}")))
				.collect();
			self.homes(&name, &first(&homes));
		}
		if self.reserves(&ty) {
			self.checking.set(true);
			let reserves: Vec<String> = (record.fields.iter().enumerate())
				.filter(|(_, f)| self.reserves(&f.ty))
				.map(|(n, f)| self.reserve(&f.ty, &format!("c.f{n}")))
				.collect();
			self.checking.set(false);
			self.reserved.set(true);
			let lifted: Vec<String> = (record.fields.iter().enumerate())
				.map(|(n, f)| self.lift(&f.ty, &format!("c.f{n}"), "take"))
				.collect();
			self.reserved.set(false);
			let build = match record.tuple {
				true => format!("{path}({})", lifted.join(", ")),
				false => {
					let fields: Vec<String> = (record.fields.iter().zip(&lifted))
						.map(|(f, l)| format!("{}: {l}", ident(&f.name)))
						.collect();
					format!("{path} {{ {} }}", fields.join(", "))
				}
			};
			self.reserved_helpers(&name, &path, &reserves.join("\n\t"), &build);
		}
		self.value_traits(&name, &path, &ty, record.traits);
		let owner = Ty::Struct(name.clone());
		for method in &record.methods {
			self.function(method, Some((&owner, ty.clone())));
		}
	}

	/// An opaque value: its bytes in a struct of `MaybeUninit` units, which any bytes a
	/// language hands back are, read and written unaligned, as a unit's alignment may be less than its own.
	fn opaque(&mut self, i: usize, opaque: &Opaque) {
		let record = &self.abi.api.records[i];
		let name = self.abi.record(i);
		let path = self.rust(&Type::Record(i));
		let ty = Type::Record(i);
		let (unit, units) = (format!("u{}", opaque.unit() * 8), opaque.units());
		self.line(format!(
			"#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {name} {{\n\tpub opaque: [::std::mem::MaybeUninit<{unit}>; {units}],\n}}\n"
		));
		self.item(format!(
			"const _: () = assert!(::std::mem::size_of::<{path}>() <= ::std::mem::size_of::<{name}>(), \"{name} is smaller than its Rust type\");\n"
		));
		// A layout check alone passes a type that lost `Copy`, which `lift_` would then drop twice.
		self.item(format!(
			"const _: fn() = {{\n\tfn copy<T: Copy>() {{}}\n\tcopy::<{path}>\n}};\n"
		));
		self.item(format!(
			"fn lift_{name}(c: &{name}, w: &str, take: bool) -> {path} {{\n\tlet _ = (w, take);\n\tunsafe {{ c.opaque.as_ptr().cast::<{path}>().read_unaligned() }}\n}}\n"
		));
		// Its size on each target, which a `rustc` that ordered its fields to leave padding
		// would change: the collector proved none can at this size.
		let sizes: Vec<String> = (record.sizes.iter())
			.map(|(target, size)| format!("\t#[cfg({CFG} = {target:?})]\n\tconst SIZE: usize = {size};\n"))
			.collect();
		self.item(format!("impl {name} {{\n{}}}\n", sizes.join("\n")));
		self.item(format!(
			"const _: () = assert!(::std::mem::size_of::<{path}>() == {name}::SIZE, \"{path} is not the size the export read, so it may have padding\");\n"
		));
		// Zeroed past its own bytes. Generic, since an `impl Trait` return hides the type it
		// writes, which the collector checked is this.
		self.item(format!(
			"fn lower_{name}<T>(v: T) -> {name} {{\n\tconst {{ assert!(::std::mem::size_of::<T>() == ::std::mem::size_of::<{path}>() && ::std::mem::align_of::<T>() == ::std::mem::align_of::<{path}>()) }};\n\tlet mut c = {name} {{ opaque: [::std::mem::MaybeUninit::zeroed(); {units}] }};\n\tunsafe {{ c.opaque.as_mut_ptr().cast::<T>().write_unaligned(v) }};\n\tc\n}}\n"
		));
		self.value_traits(&name, &path, &ty, record.traits);
		let owner = Ty::Struct(name.clone());
		for method in &record.methods {
			self.function(method, Some((&owner, ty.clone())));
		}
	}

	fn enumeration(&mut self, i: usize) {
		let e = &self.abi.api.enums[i];
		self.on = e.on;
		let name = self.abi.enumeration(i);
		let path = self.rust(&Type::Enum(i));
		let ty = Type::Enum(i);
		// One holding a handle returns a failed check of it.
		let checks = self.checks(&ty);
		let wildcard = match e.exhaustive {
			true => "",
			false => "\n\t\t_ => unreachable!(\"a variant this export does not know\"),",
		};
		// A foreign enum's variants are its type's constants. A variant without fields is
		// named with its braces, which a unit, tuple, or struct one takes alike, as a tuple
		// one whose fields a `cfg` leaves out needs: icu_collections' `StringListNotSorted()`.
		let variant = |v: &crate::ir::Variant| match e.foreign {
			true => abi::snake(&v.name).to_uppercase(),
			false => format!("{} {{}}", v.name),
		};
		if e.plain() {
			let lift: Vec<String> = (e.variants.iter())
				.map(|v| {
					let missing = self.cfg(v.on).map(|cfg| {
						format!(
							"\n\t\t#[cfg(not({cfg}))]\n\t\t{} => rt::fail(w, \"the variant is not on this library's target\"),",
							v.discriminant
						)
					});
					let arm = self.arm(v.on);
					format!(
						"{arm}\n\t\t{} => {path}::{},{}",
						v.discriminant,
						variant(v),
						missing.unwrap_or_default()
					)
				})
				.collect();
			let lower: Vec<String> = (e.variants.iter())
				.map(|v| format!("{}\n\t\t{path}::{} => {},", self.arm(v.on), variant(v), v.discriminant))
				.collect();
			self.item(format!(
				"fn lift_{name}(c: i32, w: &str) -> {path} {{\n\tmatch c {{{}\n\t\t_ => rt::fail(w, \"an enum value is invalid\"),\n\t}}\n}}\n",
				lift.concat()
			));
			self.item(format!(
				"fn lower_{name}(v: {path}) -> i32 {{\n\tmatch v {{{}{wildcard}\n\t}}\n}}\n",
				lower.concat()
			));
		} else {
			let mut members = String::new();
			for (n, variant) in e.variants.iter().enumerate().filter(|(_, v)| !v.fields.is_empty()) {
				let payload = abi::payload(&name, &variant.name);
				let mut fields = String::new();
				for (k, field) in variant.fields.iter().enumerate() {
					let _ = writeln!(fields, "\tpub f{k}: {},", rs(&self.abi.ty(&field.ty)));
				}
				self.line(format!(
					"#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {payload} {{\n{fields}}}\n"
				));
				let _ = writeln!(members, "\tpub v{n}: {payload},");
			}
			self.line(format!(
				"#[repr(C)]\n#[derive(Clone, Copy)]\npub union {name}_union {{\n{members}}}\n"
			));
			self.line(format!(
				"#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {name} {{\n\tpub tag: i32,\n\tpub u: {name}_union,\n}}\n"
			));
			let mut lift = String::new();
			let mut lower = String::new();
			let mut free = String::new();
			let mut release = String::new();
			let mut home = String::new();
			for (n, variant) in e.variants.iter().enumerate() {
				let bindings: Vec<String> = (0..variant.fields.len()).map(|k| format!("f{k}")).collect();
				let pattern = match (variant.fields.is_empty(), variant.tuple) {
					(true, _) => format!("{path}::{}", variant.name),
					(false, true) => format!("{path}::{}({})", variant.name, bindings.join(", ")),
					(false, false) => {
						let fields: Vec<String> = variant
							.fields
							.iter()
							.zip(&bindings)
							.map(|(f, b)| format!("{}: {b}", ident(&f.name)))
							.collect();
						format!("{path}::{} {{ {} }}", variant.name, fields.join(", "))
					}
				};
				let arm = self.arm(variant.on);
				if let Some(cfg) = self.cfg(variant.on) {
					let _ = write!(
						lift,
						"\n\t\t#[cfg(not({cfg}))]\n\t\t{n} => rt::fail(w, \"the variant is not on this library's target\"),"
					);
				}
				if variant.fields.is_empty() {
					let lifted = match checks {
						true => format!("Ok({pattern})"),
						false => pattern.clone(),
					};
					let _ = write!(lift, "{arm}\n\t\t{n} => {lifted},");
					let _ = write!(
						lower,
						"{arm}\n\t\t{pattern} => {name} {{ tag: {n}, u: unsafe {{ ::std::mem::zeroed() }} }},"
					);
					continue;
				}
				let payload = abi::payload(&name, &variant.name);
				self.checking.set(checks);
				let lifted: Vec<String> = variant
					.fields
					.iter()
					.enumerate()
					.map(|(k, f)| self.lift(&f.ty, &format!("p.f{k}"), "take"))
					.collect();
				self.checking.set(false);
				let build = match variant.tuple {
					true => format!("{path}::{}({})", variant.name, lifted.join(", ")),
					false => {
						let fields: Vec<String> = variant
							.fields
							.iter()
							.zip(&lifted)
							.map(|(f, l)| format!("{}: {l}", ident(&f.name)))
							.collect();
						format!("{path}::{} {{ {} }}", variant.name, fields.join(", "))
					}
				};
				let build = match checks {
					true => format!("Ok({build})"),
					false => build,
				};
				let _ = write!(
					lift,
					"{arm}\n\t\t{n} => {{\n\t\t\tlet p = unsafe {{ c.u.v{n} }};\n\t\t\t{build}\n\t\t}}"
				);
				let lowered: Vec<String> = variant
					.fields
					.iter()
					.enumerate()
					.map(|(k, f)| format!("f{k}: {}", self.lower(&f.ty, &format!("f{k}"))))
					.collect();
				let _ = write!(
					lower,
					"{arm}\n\t\t{pattern} => {name} {{ tag: {n}, u: {name}_union {{ v{n}: {payload} {{ {} }} }} }},",
					lowered.join(", ")
				);
				let releases: Vec<String> = (variant.fields.iter().enumerate())
					.filter_map(|(k, f)| self.release(&f.ty, &format!("p.f{k}")))
					.collect();
				if !releases.is_empty() {
					let _ = write!(
						release,
						"{arm}\n\t\t{n} => {{\n\t\t\tlet p = unsafe {{ c.u.v{n} }};\n\t\t\t{}\n\t\t}}",
						releases.join("\n\t\t\t")
					);
				}
				let homes: Vec<String> = (variant.fields.iter().enumerate())
					.filter_map(|(k, f)| self.home(&f.ty, &format!("p.f{k}")))
					.collect();
				if !homes.is_empty() {
					let _ = write!(
						home,
						"{arm}\n\t\t{n} => {{\n\t\t\tlet p = unsafe {{ c.u.v{n} }};\n\t\t\t{}\n\t\t}}",
						first(&homes)
					);
				}
				let frees: Vec<String> = variant
					.fields
					.iter()
					.enumerate()
					.filter_map(|(k, f)| self.free(&f.ty, &format!("p.f{k}")))
					.collect();
				if !frees.is_empty() {
					let _ = write!(
						free,
						"{arm}\n\t\t{n} => {{\n\t\t\tlet p = unsafe {{ c.u.v{n} }};\n\t\t\t{}\n\t\t}}",
						frees.join("\n\t\t\t")
					);
				}
			}
			let ret = match checks {
				true => format!("::std::result::Result<{path}, rt::Status>"),
				false => path.clone(),
			};
			self.item(format!(
				"fn lift_{name}(c: &{name}, w: &str, take: bool) -> {ret} {{\n\tlet _ = take;\n\tmatch c.tag {{{lift}\n\t\t_ => rt::fail(w, \"an enum tag is invalid\"),\n\t}}\n}}\n"
			));
			self.item(format!(
				"fn lower_{name}(v: {path}) -> {name} {{\n\tmatch v {{{lower}{wildcard}\n\t}}\n}}\n"
			));
			if self.abi.owns(&ty) {
				self.item(format!(
					"fn free_{name}(c: {name}) {{\n\tmatch c.tag {{{free}\n\t\t_ => {{}}\n\t}}\n}}\n"
				));
			}
			if self.takes_bufs(&ty, &mut Vec::new()) {
				self.item(format!(
					"fn release_{name}(c: &{name}) {{\n\tmatch c.tag {{{release}\n\t\t_ => {{}}\n\t}}\n}}\n"
				));
			}
			if self.abi.unsent(&ty) {
				self.homes(&name, &format!("match c.tag {{{home}\n\t\t_ => None,\n\t}}"));
			}
		}
		if !e.plain() && self.reserves(&ty) {
			let mut reserve = String::new();
			let mut lift = String::new();
			for (n, variant) in e.variants.iter().enumerate() {
				let arm = self.arm(variant.on);
				let fields = |lifted: &[String]| match (variant.fields.is_empty(), variant.tuple) {
					(true, _) => format!("{path}::{}", variant.name),
					(false, true) => format!("{path}::{}({})", variant.name, lifted.join(", ")),
					(false, false) => {
						let fields: Vec<String> = (variant.fields.iter().zip(lifted))
							.map(|(f, l)| format!("{}: {l}", ident(&f.name)))
							.collect();
						format!("{path}::{} {{ {} }}", variant.name, fields.join(", "))
					}
				};
				if let Some(cfg) = self.cfg(variant.on) {
					let missing = format!(
						"\n\t\t#[cfg(not({cfg}))]\n\t\t{n} => rt::fail(w, \"the variant is not on this library's target\"),"
					);
					reserve.push_str(&missing);
					lift.push_str(&missing);
				}
				if variant.fields.is_empty() {
					let _ = write!(lift, "{arm}\n\t\t{n} => {},", fields(&[]));
					continue;
				}
				self.checking.set(true);
				let reserves: Vec<String> = (variant.fields.iter().enumerate())
					.filter(|(_, f)| self.reserves(&f.ty))
					.map(|(k, f)| self.reserve(&f.ty, &format!("p.f{k}")))
					.collect();
				self.checking.set(false);
				if !reserves.is_empty() {
					let _ = write!(
						reserve,
						"{arm}\n\t\t{n} => {{\n\t\t\tlet p = unsafe {{ c.u.v{n} }};\n\t\t\t{}\n\t\t}}",
						reserves.join("\n\t\t\t")
					);
				}
				self.reserved.set(true);
				let lifted: Vec<String> = (variant.fields.iter().enumerate())
					.map(|(k, f)| self.lift(&f.ty, &format!("p.f{k}"), "take"))
					.collect();
				self.reserved.set(false);
				let _ = write!(
					lift,
					"{arm}\n\t\t{n} => {{\n\t\t\tlet p = unsafe {{ c.u.v{n} }};\n\t\t\t{}\n\t\t}}",
					fields(&lifted)
				);
			}
			let reserve = format!("match c.tag {{{reserve}\n\t\t_ => {{}}\n\t}}");
			let build = format!("match c.tag {{{lift}\n\t\t_ => rt::fail(w, \"an enum tag is invalid\"),\n\t}}");
			self.reserved_helpers(&name, &path, &reserve, &build);
		}
		self.value_traits(&name, &path, &ty, e.traits);
		let owner = self.abi.ty(&ty);
		for method in &e.methods {
			self.function(method, Some((&owner, ty.clone())));
		}
	}

	/// A record's or data enum's `home_<name>`: the thread the first present value that is
	/// not `Send` it holds stays on, which `home` reads from its C value `c`, as
	/// [`Self::home`] reads one.
	fn homes(&mut self, name: &str, home: &str) {
		self.item(format!(
			"fn home_{name}(c: &{name}, w: &str) -> Option<&'static rt::Thread> {{\n\tlet _ = (c, w);\n\t{home}\n}}\n"
		));
	}

	/// A record's or data enum's helpers for a moved argument holding one: `reserve_<name>`,
	/// running `reserve`, which reserves into `takes` what it moves out and borrows what it
	/// copies, and `lift_<name>_taken`, which makes `build` of what was reserved, unchecked.
	fn reserved_helpers(&mut self, name: &str, path: &str, reserve: &str, build: &str) {
		self.item(format!(
			"fn reserve_{name}(c: &{name}, takes: &mut rt::Takes<'_>, w: &str) -> ::std::result::Result<(), rt::Status> {{\n\tlet _ = (c, &takes, w);\n\t{reserve}\n\tOk(())\n}}\n"
		));
		self.item(format!(
			"fn lift_{name}_taken(c: &{name}, w: &str, take: bool) -> {path} {{\n\tlet _ = (w, take);\n\t{build}\n}}\n"
		));
	}

	/// A callback: its table of foreign functions, and the Rust type that implements the
	/// trait by calling them.
	fn callback(&mut self, i: usize) {
		let callback = &self.abi.api.callbacks[i];
		self.on = callback.on;
		let name = self.abi.callback(i);
		let stem = crate::abi::stem(&name);
		let path = self.path(&callback.path);
		let mut table = String::from("\tpub free: Option<unsafe extern \"C\" fn(*mut ::std::ffi::c_void)>,\n");
		let mut methods = String::new();
		for method in &callback.methods {
			let method_name = method.name();
			let member = abi::member(method);
			let c_params: Vec<String> = std::iter::once("*mut ::std::ffi::c_void".to_string())
				.chain(method.params.iter().map(|p| rs(&self.abi.ty(&p.ty))))
				.collect();
			let ret = rs(&self.abi.ty(&method.ok));
			let _ = writeln!(
				table,
				"\tpub {member}: Option<unsafe extern \"C\" fn({}) -> {ret}>,",
				c_params.join(", ")
			);
			let unwinding = format!("unsafe extern \"C-unwind\" fn({}) -> {ret}", c_params.join(", "));
			let receiver = match method.receiver {
				Some(Receiver::Mut) => "&mut self",
				_ => "&self",
			};
			let params: Vec<String> = method
				.params
				.iter()
				.enumerate()
				.map(|(n, p)| format!("p{n}: {}", self.rust(&p.ty)))
				.collect();
			let args: Vec<String> = std::iter::once("self.0.data".to_string())
				.chain(
					method
						.params
						.iter()
						.enumerate()
						.map(|(n, p)| self.view(&p.ty, &format!("p{n}"))),
				)
				.collect();
			let _ = write!(
				methods,
				"\tfn {}({receiver}{}) -> {} {{\n\t\tlet w = \"{stem}_vtable.{member}\";\n\t\tlet f = unsafe {{ (*self.0.vtable).{member} }}.unwrap_or_else(|| rt::fail(w, \"the function is null\"));\n\t\t{UNWINDING}\n\t\tlet f = unsafe {{ ::std::mem::transmute::<_, {unwinding}>(f) }};\n\t\tlet result = unsafe {{ f({}) }};\n\t\t{}\n\t}}\n",
				ident(method_name),
				params.iter().map(|p| format!(", {p}")).collect::<String>(),
				self.rust(&method.ok),
				args.join(", "),
				self.lift(&method.ok, "result", "true"),
			);
		}
		self.line(format!("#[repr(C)]\npub struct {stem}_vtable {{\n{table}}}\n"));
		self.line(format!(
			"#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {name} {{\n\tpub vtable: *const {stem}_vtable,\n\tpub data: *mut ::std::ffi::c_void,\n}}\n"
		));
		// Each item apart, as each takes the target's `#[cfg]`.
		self.item(format!(
			"/// The foreign implementation, which frees its data when dropped.\npub struct Foreign_{name}({name});\n"
		));
		self.item(format!(
			"// SAFETY: the callback's contract: its functions may be called from any thread.\nunsafe impl Send for Foreign_{name} {{}}\n"
		));
		self.item(format!(
			"// SAFETY: as above.\nunsafe impl Sync for Foreign_{name} {{}}\n"
		));
		self.item(format!(
			"impl Drop for Foreign_{name} {{\n\tfn drop(&mut self) {{\n\t\tif let Some(free) = unsafe {{ (*self.0.vtable).free }} {{\n\t\t\tunsafe {{ free(self.0.data) }};\n\t\t}}\n\t}}\n}}\n"
		));
		self.item(format!("impl {path} for Foreign_{name} {{\n{methods}}}\n"));
	}

	/// The C value lending the Rust value `e` of type `ty` to a callback for its call.
	fn view(&self, ty: &Type, e: &str) -> String {
		match ty {
			Type::Ref(_, inner) => match &**inner {
				// An opaque value is `Copy`, lent as a copy.
				Type::Record(_) => self.lower(inner, &format!("*{e}")),
				Type::Str => format!("rt::Buf::view({e}.as_bytes())"),
				Type::Path => format!("rt::Buf::view({e}.as_os_str().as_encoded_bytes())"),
				_ => format!("rt::Buf::view({e})"),
			},
			Type::String => format!("rt::Buf::view({e}.as_bytes())"),
			Type::Vec | Type::Bytes => format!("rt::Buf::view(&{e}[..])"),
			Type::PathBuf => format!("rt::Buf::view({e}.as_os_str().as_encoded_bytes())"),
			Type::Option(inner) => match &**inner {
				inner if Abi::is_buf(inner) => format!(
					"match &{e} {{ Some(v) => {}, None => rt::Buf::NONE }}",
					self.view(inner, "v")
				),
				// An inner option's buffer is lent from the outer's value, which stays put.
				Type::Option(_) => format!(
					"match &{e} {{ Some(v) => {name} {{ some: true, value: {} }}, None => {name} {{ some: false, value: unsafe {{ ::std::mem::zeroed() }} }} }}",
					self.view(inner, "(*v)"),
					name = self.abi.option(inner)
				),
				inner => format!(
					"match {e} {{ Some(v) => {name} {{ some: true, value: {} }}, None => {name} {{ some: false, value: unsafe {{ ::std::mem::zeroed() }} }} }}",
					self.view(inner, "v"),
					name = self.abi.option(inner)
				),
			},
			_ => self.lower(ty, e),
		}
	}

	/// An argument: the statement reserving each value it moves out of a handle, the
	/// statement binding it from its C parameter `c` to `local`, and the expression passing
	/// it. A future owns its arguments, so it borrows nothing from the caller.
	fn arg(&self, ty: &Type, c: &str, local: &str, future: bool) -> (String, String, String) {
		if self.moves(ty) {
			let reserve = self.reserve(ty, c);
			self.reserved.set(true);
			let lifted = self.lift(ty, c, "true");
			self.reserved.set(false);
			return (reserve, format!("let {local} = {lifted};"), local.to_string());
		}
		if self.refusable(ty) {
			let reserve = self.reserve(ty, c);
			self.reserved.set(true);
			let (stmt, pass) = self.arg_of(ty, c, local, future);
			self.reserved.set(false);
			return (reserve, stmt, pass);
		}
		let (stmt, pass) = self.arg_of(ty, c, local, future);
		(String::new(), stmt, pass)
	}

	fn arg_of(&self, ty: &Type, c: &str, local: &str, future: bool) -> (String, String) {
		match ty {
			Type::Ref(m, inner) => match (&**inner, m, future) {
				(Type::Object(i), _, _) => {
					let (binding, borrow) = self.borrow(*i, *m, c, future);
					let object = &self.abi.api.objects[*i];
					let pass = match (m, object.opaque) {
						(Mutability::Not, Some(_)) => format!("{local}.get(w)"),
						(Mutability::Mut, Some(_)) => format!("{local}.get_mut(w)"),
						// Through the borrow, then its `rt::Unsent`.
						(Mutability::Mut, None) if !object.send => format!("&mut **{local}"),
						(Mutability::Not, None) if !object.send => format!("&**{local}"),
						(Mutability::Mut, None) => format!("&mut *{local}"),
						(Mutability::Not, None) => format!("&*{local}"),
					};
					(format!("{binding} {local} = {borrow};"), pass)
				}
				// Borrowed for the call: held, freeing a buffer it took once the call returns.
				(Type::Str, Mutability::Not, false) => (
					format!("let {local} = unsafe {{ {c}.hold(w) }};"),
					format!("{local}.str(w)"),
				),
				(Type::Slice, Mutability::Not, false) => (
					format!("let {local} = unsafe {{ {c}.hold(w) }};"),
					format!("{local}.bytes()"),
				),
				(Type::Path, Mutability::Not, false) => (
					format!("let {local} = unsafe {{ {c}.hold_path(w) }};"),
					format!("{local}.path()"),
				),
				// A slice of a block is borrowed in place, as bytes are.
				(list @ Type::List(Collection::Slice, _), Mutability::Not, false) if list.block().is_some() => {
					(format!("let {local} = unsafe {{ {c}.items(w) }};"), local.to_string())
				}
				// Written back once the call returns, or as a closure's failed check unwinds out
				// of it, through the pointer the call borrows it by once every check passed (see
				// `pins`), reading it out once.
				(inner, Mutability::Mut, false) if ty.written() => (
					format!("let mut {local} = {};", self.lift(inner, c, "true")),
					format!("unsafe {{ &mut **{local}_at }}"),
				),
				(inner, m, _) => {
					let (binding, pass) = match m {
						Mutability::Mut => ("let mut", format!("&mut {local}")),
						Mutability::Not => ("let", format!("&{local}")),
					};
					(format!("{binding} {local} = {};", self.lift(inner, c, "true")), pass)
				}
			},
			// An iterator of borrowed strings or bytes, each lent from its owned copy for the call.
			Type::List(Collection::IterRef, item) => (
				format!(
					"let {local}_items = {};\n\tlet {local} = {local}_items.iter().map(|v| &v[..]).collect::<::std::vec::Vec<_>>();",
					self.lift(&Type::List(Collection::Vec, item.clone()), c, "true")
				),
				format!("::std::iter::IntoIterator::into_iter({local})"),
			),
			// `Some` of a borrow, lent as the borrow alone is: a null handle or buffer is `None`.
			Type::Option(opt) if let Type::Ref(m, inner) = &**opt => match (&**inner, future) {
				(Type::Object(i), _) => {
					let (binding, borrow) = self.borrow(*i, *m, c, future);
					let object = &self.abi.api.objects[*i];
					let pass = match (m, object.opaque) {
						(Mutability::Not, Some(_)) => format!("{local}.as_deref().map(|v| v.get(w))"),
						(Mutability::Mut, Some(_)) => format!("{local}.as_deref_mut().map(|v| v.get_mut(w))"),
						(Mutability::Mut, None) if !object.send => format!("{local}.as_deref_mut().map(|v| &mut **v)"),
						(Mutability::Not, None) if !object.send => format!("{local}.as_deref().map(|v| &**v)"),
						(Mutability::Mut, None) => format!("{local}.as_deref_mut()"),
						(Mutability::Not, None) => format!("{local}.as_deref()"),
					};
					(
						format!("{binding} {local} = if {c}.is_null() {{ None }} else {{ Some({borrow}) }};"),
						pass,
					)
				}
				(Type::Str | Type::Slice | Type::Path, false) => {
					let (hold, view) = match &**inner {
						Type::Str => ("hold", "v.str(w)"),
						Type::Slice => ("hold", "v.bytes()"),
						_ => ("hold_path", "v.path()"),
					};
					(
						format!(
							"let {local} = if {c}.is_none() {{ None }} else {{ Some(unsafe {{ {c}.{hold}(w) }}) }};"
						),
						format!("{local}.as_ref().map(|v| {view})"),
					)
				}
				// A future owns its arguments, so it lends a buffer's owned form.
				(Type::Str | Type::Slice | Type::Path, true) => (
					format!("let {local} = {};", self.lift(ty, c, "true")),
					format!("{local}.as_deref()"),
				),
				// A lifted `Vec` lends itself or, by coercion to the parameter's type, its slice,
				// since a borrowed `Vec` and a slice share their type.
				(Type::List(Collection::Vec | Collection::Slice, _), _) => {
					let (binding, borrow) = match m {
						Mutability::Mut => ("let mut", "&mut"),
						Mutability::Not => ("let", "&"),
					};
					(
						format!("{binding} {local} = {};", self.lift(ty, c, "true")),
						format!("match {borrow} {local} {{ Some(v) => Some(v), None => None }}"),
					)
				}
				_ => (
					format!("let {local} = {};", self.lift(ty, c, "true")),
					format!("{local}.as_ref()"),
				),
			},
			_ => (
				format!("let {local} = {};", self.lift(ty, c, "true")),
				local.to_string(),
			),
		}
	}

	/// The binding and expression borrowing object `i`'s handle `c` as `m` does. A future
	/// may be polled on any thread, so it holds a value that is not `Sync` exclusively.
	fn borrow(&self, i: usize, m: Mutability, c: &str, future: bool) -> (&'static str, String) {
		let exclusive = m == Mutability::Mut || (future && !self.abi.api.objects[i].sync);
		let borrow = match (exclusive, future) {
			(false, false) => self.shared(i),
			(true, false) => "borrow_mut",
			(false, true) => "borrow_arc",
			(true, true) => "borrow_mut_arc",
		};
		let binding = match m {
			Mutability::Mut => "let mut",
			Mutability::Not => "let",
		};
		// A type no export can misuse is borrowed shared for a call uncounted.
		if !exclusive && !future && !self.abi.checked[i] {
			return (
				binding,
				format!("unsafe {{ rt::Object::<{}>::peek({c}, w) }}", self.object_path(i)),
			);
		}
		// A borrow that excludes writes past a shared call names the function holding it,
		// for a check it refuses meanwhile to report.
		let held = match (exclusive || future, &*self.holder.borrow()) {
			(true, Some(holder)) => format!(".map(|b| b.held_by(c\"{holder}\"))"),
			_ => String::new(),
		};
		(
			binding,
			self.checked(&format!(
				"unsafe {{ rt::Object::<{}>::{borrow}({c}, w) }}{held}",
				self.object_path(i)
			)),
		)
	}

	/// The out pointers a call's value is written through: one per element of a tuple.
	fn outs(function: &Function) -> Vec<String> {
		match &function.ok {
			Type::Unit => Vec::new(),
			Type::Tuple(elements) => (0..elements.len()).map(|n| format!("out{n}")).collect(),
			_ => vec!["out".to_string()],
		}
	}

	/// The statements that hand a call's `result` to C: return it, or for a fallible
	/// function or a tuple, write it through its out pointers or `err`, and return whether
	/// it succeeded.
	fn finish(&self, function: &Function, ok: &Type, ret: (&str, &str, &str)) -> String {
		let (ok_value, ready, error) = ret;
		let write = |ty: &Type, out: &str, v: &str| {
			format!(
				"unsafe {{ rt::write::<{}>({out}.cast(), || {}) }};",
				rs(&self.abi.ty(ty)),
				self.lower(ty, v)
			)
		};
		// The outs C passes follow what the function returns, which `ok` may own.
		let write_ok = match (&function.ok, ok) {
			(_, Type::Unit) => String::new(),
			(Type::Tuple(_), Type::Tuple(elements)) => {
				let names: Vec<String> = (0..elements.len()).map(|n| format!("v{n}")).collect();
				let writes: Vec<String> = elements
					.iter()
					.zip(Self::outs(function))
					.zip(&names)
					.map(|((ty, out), v)| write(ty, &out, v))
					.collect();
				// The trailing comma makes `(v0,)` a tuple pattern, not parentheses.
				format!("let ({},) = v;\n\t{}", names.join(", "), writes.join("\n\t"))
			}
			(_, ok) => write(ok, "out", "v"),
		};
		match &function.err {
			None if ok_value.is_empty() => match (&function.ok, ok) {
				(_, Type::Unit) => "result".to_string(),
				(Type::Tuple(_), _) => format!("let v = result;\n\t{write_ok}"),
				_ => self.lower(ok, "result"),
			},
			None => match ok {
				Type::Unit => format!("let _ = result;\n\t{ready}"),
				_ => format!("let v = result;\n\t{write_ok}\n\t{ready}"),
			},
			// A `()` error is no value: only the return says it.
			Some(Type::Unit) => format!(
				"match result {{\n\t\tOk(v) => {{\n\t\t\tlet _ = &v;\n\t\t\t{write_ok}\n\t\t\t{ready}\n\t\t}}\n\t\tErr(()) => {{\n\t\t\t{error}\n\t\t}}\n\t}}"
			),
			Some(err) => {
				// What an exclusive lend fails with holds no borrow.
				let holding = self.holding.replace(false);
				let lowered = self.lower(err, "e");
				self.holding.set(holding);
				format!(
					"match result {{\n\t\tOk(v) => {{\n\t\t\tlet _ = &v;\n\t\t\t{write_ok}\n\t\t\t{ready}\n\t\t}}\n\t\tErr(e) => {{\n\t\t\tunsafe {{ rt::write::<{}>(err.cast(), || {lowered}) }};\n\t\t\t{error}\n\t\t}}\n\t}}",
					rs(&self.abi.ty(err)),
				)
			}
		}
	}

	/// An exported function, a method of `owner` if it has one: its C type, and its type.
	fn function(&mut self, function: &Function, owner: Option<(&Ty, Type)>) {
		let on = std::mem::replace(&mut self.on, function.on);
		// A function only a `std_ref` carries has no legacy form, only its twin, though the
		// export refuses it until every binding takes a `std_ref`.
		if !function.strict {
			let name = self.abi.function_name(function, owner.as_ref().map(|(ty, _)| *ty));
			*self.holder.borrow_mut() = Some(name);
			self.function_as(function, owner.clone(), None, None);
		}
		if let Some(twin) = self.abi.twin(function, owner.as_ref().map(|(ty, _)| *ty)) {
			*self.holder.borrow_mut() = Some(twin.export.call.name.clone());
			self.c_only = true;
			self.function_as(function, owner, None, Some(twin));
			self.c_only = false;
		}
		*self.holder.borrow_mut() = None;
		self.on = on;
	}

	/// `function`, or with `setter`, a slot's setter, which lifts what `function` takes into
	/// the slot it takes first, in place of a call, or with `twin`, its `_ref` twin.
	fn function_as(
		&mut self,
		function: &Function,
		owner: Option<(&Ty, Type)>,
		setter: Option<Setter<'_>>,
		twin: Option<abi::Twin>,
	) {
		let (export, twin) = match (&setter, twin) {
			(Some(setter), _) => (
				Export {
					call: setter.sig.clone(),
					named: setter.sig.name.clone(),
					future: None,
					homed: false,
					held: setter.sig.name.clone(),
				},
				None,
			),
			(
				None,
				Some(abi::Twin {
					export,
					receiver,
					params,
					returns,
				}),
			) => (
				export,
				Some(TwinAt {
					receiver,
					params,
					returns,
				}),
			),
			(None, None) => (self.abi.export(function, owner.as_ref().map(|(ty, _)| *ty)), None),
		};
		// The borrows a twin takes as `std_ref`s, whose use may fail.
		let refs: Vec<Type> = (twin.iter())
			.flat_map(|twin| {
				let receiver = twin.receiver.map(abi::Lent::Object);
				receiver.into_iter().chain(twin.params.iter().flatten().copied())
			})
			.flat_map(|lent| match lent {
				abi::Lent::Object(i) => [Mutability::Not, Mutability::Mut]
					.map(|m| Type::Ref(m, Box::new(Type::Object(i))))
					.to_vec(),
				abi::Lent::Bytes => [Type::Str, Type::Slice]
					.map(|ty| Type::Ref(Mutability::Not, Box::new(ty)))
					.to_vec(),
			})
			.collect();
		let name = export.call.name.clone();
		let status = export.call.status();
		self.checking.set(status.is_some());
		// An eager call borrows its arguments only for the call, as a synchronous one does,
		// unless the future it returns borrows them: it then owns them, as an `async fn`'s
		// future does, and holds each it lends in place until the future is dropped.
		let future = function.future && (!function.eager || function.holds);
		let mut held = Vec::new();
		// Each argument's statements: those that cannot fail a check first, so what C gave
		// Rust, such as a kept closure or a buffer, drops if a check fails; then those that
		// check a handle and take nothing, then the reserved ones, lifted once every check
		// passed, so a call that fails a check changes nothing. A reserved argument's
		// buffers are freed if the call is refused before it lifts them.
		let mut checks = Vec::new();
		let mut reserves = Vec::new();
		let mut moves = Vec::new();
		let mut stmts = Vec::new();
		let mut releases = Vec::new();
		// What gives back the exclusive lend each value a call ends held, once it returns.
		let mut ended = Vec::new();
		let mut sort = |ty: &Type, (reserve, stmt, _): &(String, String, String)| match (
			reserve.is_empty(),
			self.checks(ty) || refs.contains(ty),
		) {
			(false, _) => {
				reserves.push(reserve.clone());
				moves.push(stmt.clone());
			}
			(true, true) => checks.push(stmt.clone()),
			(true, false) => stmts.push(stmt.clone()),
		};
		let mut args = Vec::new();
		let mut params = Vec::new();
		let mut c_params = export.call.params.iter();
		if setter.is_some() {
			let (_, slot) = c_params.next().expect("a setter takes its slot");
			params.push(format!("slot: {}", rs(slot)));
		}
		let receiver_ty = owner.as_ref().zip(function.receiver);
		if let Some(((_, owner_type), receiver)) = &receiver_ty {
			let (_, c_ty) = c_params.next().expect("a method takes self");
			params.push(format!("this: {}", rs(c_ty)));
			match owner_type {
				Type::Object(i) => {
					let ty = match receiver {
						Receiver::Ref => Type::Ref(Mutability::Not, Box::new(Type::Object(*i))),
						Receiver::Mut => Type::Ref(Mutability::Mut, Box::new(Type::Object(*i))),
						Receiver::Owned => Type::Object(*i),
					};
					let made = match receiver {
						_ if twin.as_ref().is_some_and(|twin| twin.receiver.is_some()) => {
							self.held(*i, receiver_mutability(*receiver), "this", "a_self")
						}
						// The receiver's exclusive borrow, kept alive past the call by the
						// handle it returns, as Rust keeps it while that value lives.
						Receiver::Mut if function.lends_mut => {
							let (_, borrow) = self.borrow(*i, Mutability::Mut, "this", true);
							let pass = match self.abi.api.objects[*i].send {
								true => "a_self",
								false => "&mut **a_self",
							};
							(
								String::new(),
								format!(
									"let mut a_self_loan = {borrow};\n\tlet a_self = unsafe {{ a_self_loan.lend() }};"
								),
								pass.to_string(),
							)
						}
						Receiver::Owned if self.ends(function, *i) => {
							ended.push(format!(
								"unsafe {{ rt::Object::<{}>::end(this) }};",
								self.object_path(*i)
							));
							self.ending(*i, "this", "a_self")
						}
						_ => self.arg(&ty, "this", "a_self", future),
					};
					if function.ties && self.abi.held[*i] {
						sort(
							&Type::Object(*i),
							&(String::new(), self.unheld(*i, "this"), String::new()),
						);
					}
					sort(&ty, &made);
					// Through each `Deref` to the type whose method it is, as Rust's auto-deref.
					let deref = match receiver {
						Receiver::Mut => "::std::ops::DerefMut::deref_mut",
						_ => "::std::ops::Deref::deref",
					};
					args.push((0..function.derefs).fold(made.2, |pass, _| format!("{deref}({pass})")));
					if function.holds && *receiver != Receiver::Owned {
						held.push("a_self".to_string());
					}
				}
				value => {
					if function.holds && *receiver != Receiver::Owned {
						held.push("a_self".to_string());
					}
					// Read through a pointer, so the caller keeps it, and for `&mut self`
					// written back through it once the call returns.
					let lifted = self.lift(value, "unsafe { *this }", "false");
					let stmt = match receiver {
						Receiver::Mut => format!("let mut a_self = {lifted};"),
						_ => format!("let a_self = {lifted};"),
					};
					sort(value, &(String::new(), stmt, String::new()));
					args.push(match receiver {
						Receiver::Owned => "a_self".to_string(),
						Receiver::Ref => "&a_self".to_string(),
						Receiver::Mut if !function.future => "unsafe { &mut **a_self_at }".to_string(),
						Receiver::Mut => "&mut a_self".to_string(),
					});
				}
			}
		}
		// Each parameter's place among Rust's after `self`, past the `()` ones C does not
		// pass and a future's context, which is the poll's.
		let omitted = |at: &usize| {
			function.units.contains(at)
				|| (function.future && function.task.as_ref().is_some_and(|task| task.at == *at))
		};
		let mut places = (0..).filter(|at| !omitted(at));
		// The env Kotlin's glue passes, which every JNI value the call takes is of.
		if let Some(k) = function.params.iter().position(|p| p.ty == Type::Jni(Jni::Env)) {
			let guard = format!(
				"let mut jni_guard = unsafe {{ ::{}::AttachGuard::from_unowned(p{k}.cast()) }};\n\tlet jni_env = jni_guard.borrow_env_mut();",
				reached("jni")
			);
			sort(&Type::Jni(Jni::Env), &(String::new(), guard, String::new()));
		}
		for (n, param) in function.params.iter().enumerate() {
			let place = places.next().expect("a place for each parameter");
			let (_, c_ty) = c_params.next().expect("a C parameter for each");
			params.push(format!("p{n}: {}", rs(c_ty)));
			if let Type::Closure(closure) = &param.ty {
				let (_, data) = c_params.next().expect("a lent function's data");
				params.push(format!("p{n}_data: {}", rs(data)));
				if closure.kept {
					let (_, free) = c_params.next().expect("a kept function's free");
					params.push(format!("p{n}_free: {}", rs(free)));
				}
			}
			let made = match &function.task {
				// A context made of C's waker, lent for the call.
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
						format!(
							"// SAFETY: the header hands the call this waker, which it now owns, and its functions may be called from any thread.\n\tlet a{n}_waker = unsafe {{ p{n}.lift() }};\n\t{binding} a{n} = ::std::task::Context::from_waker(&a{n}_waker);"
						),
						pass,
					)
				}
				_ if param.ty == Type::Jni(Jni::Env) => (String::new(), String::new(), "&mut *jni_env".to_string()),
				_ if param.ty == Type::Jni(Jni::Object) => (
					String::new(),
					format!(
						"let a{n} = unsafe {{ ::{}::objects::JObject::from_raw(&*jni_env, p{n}.cast()) }};",
						reached("jni")
					),
					format!("a{n}"),
				),
				_ if param.interned && *param.ty.base() == Type::Slice => (
					String::new(),
					format!("let a{n} = rt::intern_bytes(unsafe {{ p{n}.hold(w) }}.bytes());"),
					format!("a{n}"),
				),
				_ if param.interned => (
					String::new(),
					format!("let a{n} = rt::intern(unsafe {{ p{n}.hold(w) }}.str(w));"),
					format!("a{n}"),
				),
				// A future made of a `Poll` owns a future C implements, and lends it pinned to
				// each poll.
				Some(_) if function.future && param.ty == Type::Future => (
					String::new(),
					format!(
						"// SAFETY: the header hands the call this future, which it now owns, and its functions may be called from any thread, one at a time.\n\tlet mut a{n} = unsafe {{ p{n}.lift(w) }};"
					),
					format!("::std::pin::Pin::new(&mut a{n})"),
				),
				_ => {
					let lent = match &param.ty {
						Type::Option(inner) => matches!(**inner, Type::Ref(..)),
						ty => matches!(ty, Type::Ref(..)),
					};
					if function.holds && lent {
						held.push(format!("a{n}"));
					}
					// A handle an exclusive lend may have returned, as C passes one: by value,
					// borrowed, or as `Some` of either.
					let top = match &param.ty {
						Type::Option(inner) => inner,
						ty => ty,
					};
					let held_object = match top {
						Type::Ref(_, inner) => match **inner {
							Type::Object(j) => Some(j),
							_ => None,
						},
						Type::Object(j) => Some(*j),
						_ => None,
					}
					.filter(|&j| self.abi.held[j]);
					if let Some(j) = held_object
						&& function.ties
					{
						sort(
							&Type::Object(j),
							&(String::new(), self.unheld(j, &format!("p{n}")), String::new()),
						);
					}
					let at = twin.as_ref().and_then(|twin| twin.params[n]);
					let made = match (&param.ty, held_object) {
						(Type::Ref(m, inner), _) if let Some(lent) = at => match lent {
							abi::Lent::Object(j) => self.held(j, *m, &format!("p{n}"), &format!("a{n}")),
							abi::Lent::Bytes => self.held_bytes(inner, &format!("p{n}"), &format!("a{n}")),
						},
						(Type::Object(j), Some(_)) if self.ends(function, *j) => {
							ended.push(format!(
								"unsafe {{ rt::Object::<{}>::end(p{n}) }};",
								self.object_path(*j)
							));
							self.ending(*j, &format!("p{n}"), &format!("a{n}"))
						}
						_ => self.arg(&param.ty, &format!("p{n}"), &format!("a{n}"), future),
					};
					if !made.0.is_empty()
						&& let Some(release) = self.release(&param.ty, &format!("p{n}"))
					{
						releases.push(release);
					}
					made
				}
			};
			if !made.1.is_empty() {
				sort(&param.ty, &made);
			}
			args.push(made.2);
		}
		drop(sort);
		let mut stmts = {
			let mut all = stmts;
			all.extend(checks);
			let reserved = !reserves.is_empty();
			// Only a call with a status returns on a failed check; one without aborts.
			let release = (status.is_some() && !releases.is_empty()).then(|| releases.join(" "));
			if reserved {
				all.insert(
					0,
					"let mut reserved = rt::Takes::default();\n\tlet takes = &mut reserved;".to_string(),
				);
				if let Some(release) = &release {
					all.insert(0, format!("let unlifted = rt::Unlifted::new(|| {{ {release} }});"));
				}
				all.extend(reserves);
				all.push("takes.commit();".to_string());
				if release.is_some() {
					all.push("unlifted.lifted();".to_string());
				}
			}
			all.extend(moves);
			// The copies are made, so their borrows end before the call runs.
			if reserved {
				all.push("drop(reserved);".to_string());
			}
			all
		};
		// Each owned argument the call lends moves to the heap, where it stays while the
		// future borrows it, and the call reborrows it through the reference it is now.
		for local in &held {
			stmts.push(format!(
				"let {local}_held = rt::Pinned::new({local});\n\tlet {local} = unsafe {{ {local}_held.get() }};"
			));
		}
		for arg in &mut args {
			for local in &held {
				*arg = deref_local(arg, local);
			}
		}
		// A future made of a `Poll` calls the function at each poll, passing the poll's
		// context, or a value made from its waker and kept until the next poll, so what that
		// poll registers stays registered.
		let mut made = String::new();
		// Each argument C does not pass, by its place among Rust's parameters after `self`,
		// inserted in order so each lands where Rust takes it.
		let mut extra: Vec<(usize, String)> = function.units.iter().map(|&at| (at, "()".to_string())).collect();
		if let Some(task) = function.task.as_ref().filter(|_| function.future) {
			let pass = match &task.kind {
				TaskKind::Context(Mutability::Mut) => "&mut *t_cx".to_string(),
				TaskKind::Context(Mutability::Not) => "&*t_cx".to_string(),
				TaskKind::Made { object, make } => {
					made = format!(
						"let t_made = t_held.insert(<{}>::{make}(::std::task::Context::waker(t_cx).clone()));\n\t\t\t",
						self.rust(&Type::Object(*object))
					);
					"&*t_made".to_string()
				}
			};
			extra.push((task.at, pass));
		}
		extra.sort_by_key(|(at, _)| *at);
		for (at, arg) in extra {
			args.insert(usize::from(receiver_ty.is_some()) + at, arg);
		}
		// Rust writes back what the call left in each value C passed for `&mut`, on every
		// path, errors included, and in a value's `&mut self`, in place.
		// Each value written back, taken from drop's reach only once every check passed, so a
		// refused call drops it as any other argument.
		let pin = |local: &str| {
			format!(
				"\n\tlet mut {local} = ::std::mem::ManuallyDrop::new({local});\n\tlet {local}_at = &raw mut {local};"
			)
		};
		let mut pins = String::new();
		let mut writes: String = match &receiver_ty {
			Some(((_, value), Receiver::Mut)) if !matches!(value, Type::Object(_)) => {
				pins += &pin("a_self");
				// The caller handed over the value's buffers, which Rust copied: they go as
				// their replacement is written. A view frees nothing.
				let free = match self.free(value, "old") {
					Some(free) => format!("\n\tlet old = unsafe {{ this.read() }};\n\t{free}"),
					None => String::new(),
				};
				format!(
					"\n\tlet a_self = ::std::mem::ManuallyDrop::into_inner(unsafe {{ a_self_at.read() }});{free}\n\tunsafe {{ this.write({}) }};",
					self.lower(value, "a_self")
				)
			}
			_ => String::new(),
		};
		writes += &(function.params.iter().enumerate())
			.filter(|(_, param)| param.ty.written())
			.map(|(n, param)| {
				let Type::Ref(_, inner) = &param.ty else {
					unreachable!("a written parameter is `&mut`")
				};
				let out = Abi::written(function, &crate::abi::escape(&param.name));
				pins += &pin(&format!("a{n}"));
				format!(
					"\n\tlet a{n} = ::std::mem::ManuallyDrop::into_inner(unsafe {{ a{n}_at.read() }});\n\tunsafe {{ rt::write::<{}>({out}.cast(), || {}) }};",
					rs(&self.abi.ty(inner)),
					self.lower(inner, &format!("a{n}"))
				)
			})
			.collect::<String>();
		let mut callee = match &owner {
			Some((_, owner_type)) => format!("<{}>::{}", self.rust(owner_type), ident(function.name())),
			None => self.path(&function.path),
		};
		let mut turbofish = String::new();
		if let Some(instance) = function.instance.as_ref().filter(|i| !i.args.is_empty()) {
			let args: Vec<String> = (instance.args.iter())
				.map(|ty| ty.as_ref().map_or_else(|| "_".to_string(), |ty| self.rust(ty)))
				.collect();
			turbofish = format!("::<{}>", args.join(", "));
			callee = format!("{callee}{turbofish}");
		}
		let call = match function.access {
			// A method of the type the receiver derefs to, which the glue need not name: its
			// receiver is that type's already, whose inherent method a call finds first.
			Access::Call if function.derefs > 0 => {
				format!(
					"({}).{}{turbofish}({})",
					args[0],
					ident(function.name()),
					args[1..].join(", ")
				)
			}
			Access::Call => format!("{callee}({})", args.join(", ")),
			Access::Field {
				set: false,
				through,
				read,
				..
			} => {
				let deref = if through { "*" } else { "" };
				let field = format!("({}).{}", args[0], ident(function.name()));
				// An unaligned field of a packed struct is no reference's target: it is
				// copied out, or read into a `ManuallyDrop` that the struct still owns.
				match read {
					Read::Borrow => format!("&{deref}{field}"),
					Read::Copy => format!("&{deref}{{ {field} }}"),
					Read::Take => format!(
						"&{deref}*::std::mem::ManuallyDrop::new(unsafe {{ ::std::ptr::addr_of!({field}).read_unaligned() }})"
					),
				}
			}
			Access::Field { set: true, .. } => format!("({}).{} = {}", args[0], ident(function.name()), args[1]),
			Access::Const => callee,
			Access::Parse => format!(
				"<{} as ::std::str::FromStr>::from_str({}).map_err(|e| ::std::string::ToString::to_string(&e))",
				self.rust(&owner.as_ref().expect("a parse has its type").1),
				args[0]
			),
			Access::Text => format!("::std::string::ToString::to_string({})", args[0]),
		};
		// A setter sets its slot with what it lifted, which a `Result` wraps.
		let call = match &setter {
			Some(setter) => {
				let value = args.first().cloned().unwrap_or_else(|| "()".to_string());
				let value = match setter.wrap {
					Some(wrap) => format!("{wrap}({value})"),
					None => value,
				};
				format!(
					"/* SAFETY: the header lends a setter the slot, of its output, of the poll calling it. */ unsafe {{ rt::Slot::<{}>::set(slot.cast(), {value}, w) }}",
					setter.output
				)
			}
			None => call,
		};
		if function.lends && twin.is_none() {
			let Some((_, Type::Object(i))) = &owner else {
				unreachable!("a lent return is a method of an object's")
			};
			let lender = match self.abi.api.objects[*i].sync {
				true => "lender",
				false => "lender_local",
			};
			stmts.push(format!(
				"let lender = unsafe {{ rt::Object::<{}>::{lender}(this, w) }};",
				self.object_path(*i)
			));
		}
		let body = stmts.join("\n\t");
		// The threads the values that are not `Send` it takes stay on, at its top or nested
		// in a record, enum, list, or tuple, the first present of which decides the thread
		// it runs on; a JNI env is its thread's, so a call taking one stays on that thread.
		let mut unsent: Vec<String> = Vec::new();
		if !function.jni() {
			let receiver = match &receiver_ty {
				Some(((_, Type::Object(i)), _)) => self.home(&Type::Object(*i), "this"),
				// Read through a pointer, as its lift does.
				Some(((_, value), _)) => self.home(value, "unsafe { *this }"),
				None => None,
			};
			unsent.extend(receiver);
			for (n, param) in function.params.iter().enumerate() {
				unsent.extend(self.home(&param.ty, &format!("p{n}")));
			}
		}
		let unwind = self.unwind.clone();
		let away = |name: &str, params: &[String]| away(name, params, &unsent, Some(&unwind));
		if let Some(abi::Future { start, poll, free, .. }) = &export.future {
			// A function that is not `async` runs when called, and what it returns
			// borrows nothing, so it is called now; an `async fn` runs when polled.
			let (now, later) = match (function.eager, &function.task) {
				(true, _) if function.holds => {
					let held: String = held.iter().map(|local| format!("{local}_held, ")).collect();
					(
						format!("\n\tlet future = rt::Holding::new({call}, ({held}));"),
						"future".to_string(),
					)
				}
				(true, _) => (format!("\n\tlet future = {call};"), "future".to_string()),
				(false, None) => (String::new(), call),
				(false, Some(task)) => {
					let held = match task.kind {
						TaskKind::Made { .. } => "let mut t_held = None;\n\t\t",
						TaskKind::Context(_) => "",
					};
					(
						String::new(),
						format!(
							"{{\n\t\t{held}::std::future::poll_fn(move |t_cx: &mut ::std::task::Context<'_>| {{\n\t\t\t{made}{call}\n\t\t}})\n\t\t}}"
						),
					)
				}
			};
			// The value C takes is lowered when it polls, outside the future, so a result
			// borrowing what the future holds is cloned before the future ends.
			let (ok, own) = owned(&function.ok);
			let later = match (own, &function.err) {
				(None, _) => format!("{later}.await"),
				(Some(own), Some(_)) => format!("{later}.await.map(|v| {own})"),
				(Some(own), None) => format!("{{ let v = {later}.await; {own} }}"),
			};
			// A `String` error may stand for another crate's, which may borrow what the
			// future owns, so it becomes its message before the future ends.
			let later = match &function.err {
				Some(Type::String) => format!("{later}.map_err(|e| ::std::string::ToString::to_string(&e))"),
				_ => later,
			};
			let bind: String = Self::outs(function)
				.iter()
				.enumerate()
				.map(|(n, out)| format!("let {out} = outs[{n}];\n\t\t\t"))
				.collect();
			// The make's body, emitted again inside `<fn>_start` so its aborts name the
			// function C called.
			let make = format!(
				"{body}{now}\n\trt::Future::{}(async move {{ {later} }}, move |result, outs: &[*mut ::std::ffi::c_void], err: *mut ::std::ffi::c_void| -> i32 {{\n\t\tlet _ = (outs, err);\n\t\t{bind}{}\n\t}})",
				match (function.send, self.abi.unsent_future(function)) {
					(false, _) => "unsent",
					(true, true) => "lending",
					(true, false) => "new",
				},
				self.finish(function, &ok, ("v", "rt::READY", "rt::ERROR"))
			);
			self.checking.set(false);
			let status_param = status.map(|status| format!("{status}: *mut i32"));
			let make_params: Vec<String> = params.iter().chain(&status_param).cloned().collect();
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}({}) -> *mut rt::Future {{\n\tlet w = \"{name}\";\n\tlet _ = w;\n\t{}{}\n}}\n",
				make_params.join(", "),
				away(&name, &make_params),
				wrap(status, "*mut rt::Future", &make)
			));
			if export.homed {
				self.export(homed(&name, &make_params, "*mut rt::Future", &unsent, &self.unwind));
			}
			let poll_params: Vec<String> = poll.params[2..]
				.iter()
				.map(|(n, ty)| format!("{n}: {}", rs(ty)))
				.collect();
			let outs: Vec<String> = Self::outs(function).iter().map(|out| format!("{out}.cast()")).collect();
			let outs = outs.join(", ");
			let err = match function.err {
				Some(Type::Unit) | None => "::std::ptr::null_mut()",
				Some(_) => "err.cast()",
			};
			// Only a poll of a future that is not `Send` can fail, on another thread.
			let poll_status = poll.status().unwrap_or("::std::ptr::null_mut()");
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(future: *mut rt::Future, waker: rt::Waker{}) -> i32 {{\n\t// SAFETY: as the header says, C polls a live future it made, with places for the results and either the waker the future holds or one it hands over, which even a refused poll takes.\n\tunsafe {{ rt::Future::poll(future, waker, &[{outs}], {err}, {poll_status}, \"{}\") }}\n}}\n",
				poll.name,
				poll_params.iter().map(|p| format!(", {p}")).collect::<String>(),
				poll.name
			));
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(future: *mut rt::Future) {{\n\tunsafe {{ rt::Future::free(future) }}\n}}\n",
				free.name
			));
			// The call and its first poll in one: most futures are ready at once. A failed
			// check writes its status and returns before `future` is written. It runs on the
			// thread that made it, so takes no status of its poll's.
			let poll_outs = poll_params.len() - usize::from(poll.status().is_some());
			let start_params: Vec<String> = (params.iter().cloned())
				.chain(poll_params.into_iter().take(poll_outs))
				.chain(["future: *mut *mut rt::Future".to_string()])
				.chain(status_param)
				.collect();
			let started = format!(
				"let made = {{\n\t{make}\n\t}};\n\tunsafe {{ rt::Future::start(made, &[{outs}], {err}, future, w) }}"
			);
			self.export(format!(
				"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}({}) -> i32 {{\n\tlet w = \"{}\";\n\tlet _ = w;\n\t{}{}\n}}\n",
				start.name,
				start_params.join(", "),
				start.name,
				away(&start.name, &start_params),
				wrap(status, "i32", &started)
			));
			if export.homed {
				self.export(homed(&start.name, &start_params, "i32", &unsent, &self.unwind));
			}
			return;
		}
		let outs: Vec<String> = export.call.params[params.len()..]
			.iter()
			.map(|(n, ty)| format!("{n}: {}", rs(ty)))
			.collect();
		params.extend(outs);
		let ret = rs(&export.call.ret);
		self.lends = function.lends && twin.is_none();
		self.holding.set(function.lends_mut);
		let finish = match twin
			.as_ref()
			.and_then(|twin| twin.returns.map(|returns| (twin, returns)))
		{
			Some((twin, returns)) => self.lent(function, twin, returns),
			None if function.err.is_some() => self.finish(function, &function.ok, ("v", "true", "false")),
			None => self.finish(function, &function.ok, ("", "", "")),
		};
		self.lends = false;
		self.holding.set(false);
		let ended: String = ended.iter().map(|end| format!("\n\t{end}")).collect();
		let call = match (function.collect, &function.err, &function.access) {
			// An iterator's items, all taken now.
			(true, ..) => format!("::std::iter::Iterator::collect::<::std::vec::Vec<_>>({call})"),
			// A parse's error is its message already.
			(_, _, Access::Parse) => call,
			// A `String` error may stand for another crate's, as its message.
			(_, Some(Type::String), _) => format!("({call}).map_err(|e| ::std::string::ToString::to_string(&e))"),
			_ => call,
		};
		// A Java exception the call left pending is what Kotlin gets, as from any native
		// method: nothing is written for Kotlin's glue to read, and the result drops with
		// the exception taken, since a destructor may call into Kotlin, then throws it again.
		// It returns past the writes, which take every pinned value back: the collector refuses
		// a `&mut` value, `self` included, beside a JNI value, so there is none.
		let pending = match function.jni() {
			true => {
				assert!(pins.is_empty(), "a JNI function writes nothing back");
				let zero = match status {
					Some(_) => "Ok(unsafe { ::std::mem::zeroed() })",
					None => "unsafe { ::std::mem::zeroed() }",
				};
				format!(
					"\n\tif let Some(thrown) = jni_env.exception_occurred() {{\n\t\tjni_env.exception_clear();\n\t\tdrop(result);\n\t\tlet _ = jni_env.throw(thrown);\n\t\tif !jni_env.exception_check() {{\n\t\t\t::std::process::abort();\n\t\t}}\n\t\treturn {zero};\n\t}}"
				)
			}
			false => String::new(),
		};
		self.checking.set(false);
		self.export(format!(
			"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}({}) -> {ret} {{\n\tlet w = \"{name}\";\n\tlet _ = w;\n\t{}{}\n}}\n",
			params.join(", "),
			away(&name, &params),
			wrap(status, &ret, &format!("{body}{pins}\n\t{}{ended}{pending}{writes}\n\t{finish}", unwound(&call, &format!("{ended}{writes}"))))
		));
		if export.homed {
			self.export(homed(&name, &params, &ret, &unsent, &self.unwind));
		}
	}

	/// An object `i` a twin takes as the `std_ref` `c`, borrowed as `m` says into `local`: the
	/// statement binding it, and the expression passing it.
	fn held(&self, i: usize, m: Mutability, c: &str, local: &str) -> (String, String, String) {
		let (held, binding, pass) = match (m, self.abi.api.objects[i].sync) {
			(Mutability::Not, true) => ("used", "let", format!("&*{local}")),
			(Mutability::Not, false) => ("used_local", "let", format!("&*{local}")),
			(Mutability::Mut, _) => ("used_mut", "let mut", format!("&mut *{local}")),
		};
		let held = self.checked(&format!(
			"unsafe {{ rt::Object::<{}>::{held}({c}, w) }}",
			self.object_path(i)
		));
		(String::new(), format!("{binding} {local} = {held};"), pass)
	}

	/// The `&str` or `&[u8]`, as `ty` says, a twin takes as the `std_str_ref` or `std_ref` `c`,
	/// borrowed into `local`: the statement binding it, and the expression passing it.
	fn held_bytes(&self, ty: &Type, c: &str, local: &str) -> (String, String, String) {
		let used = match ty {
			Type::Str => "UsedStr",
			_ => "UsedBytes",
		};
		let held = self.checked(&format!("unsafe {{ rt::{used}::of({c}, w) }}"));
		(String::new(), format!("let {local} = {held};"), format!("&*{local}"))
	}

	/// The statements handing a twin's call's `result`, a borrow, to C as the `std_ref` its
	/// lenders name: returned, or for a fallible call, written through `out`.
	fn lent(&self, function: &Function, twin: &TwinAt, (m, lent): (Mutability, abi::Lent)) -> String {
		let objects = &self.abi.api.objects;
		let sync = |lent: abi::Lent| match lent {
			abi::Lent::Object(i) => objects[i].sync,
			abi::Lent::Bytes => true,
		};
		// Each lender's local, whether what it holds is `Sync`, and how it lent.
		let lenders: Vec<(String, bool, Mutability)> = (function.lenders.iter())
			.map(|arg| match arg {
				Arg::Receiver => (
					"a_self".to_string(),
					objects[twin
						.receiver
						.expect("a twin returns a borrow of what it takes as a std_ref")]
					.sync,
					receiver_mutability(function.receiver.expect("a method lends its receiver")),
				),
				Arg::Param(n) => {
					let Type::Ref(m, _) = &function.params[*n].ty else {
						unreachable!("a twin returns a borrow of what it takes as a std_ref")
					};
					(
						format!("a{n}"),
						sync(twin.params[*n].expect("a twin returns a borrow of what it takes as a std_ref")),
						*m,
					)
				}
				Arg::Unpassed => unreachable!("a twin returns a borrow of what it takes as a std_ref"),
			})
			.collect();
		let lends: Vec<String> = (lenders.iter())
			.map(|(local, sync, m)| match m {
				Mutability::Not => format!("{local}.lends()"),
				Mutability::Mut => format!("{local}.lends_mut({})", !sync),
			})
			.collect();
		let lends = lends.join(", ");
		// Read before the lenders lend, which a `&mut` loan of the borrowed value would end.
		let (ptr, len) = match (lent, m) {
			(abi::Lent::Object(_), Mutability::Not) => ("::std::ptr::from_ref(v).cast()", "0"),
			(abi::Lent::Object(_), Mutability::Mut) => ("::std::ptr::from_mut(v).cast_const().cast()", "0"),
			(abi::Lent::Bytes, Mutability::Not) => ("v.as_ptr().cast()", "v.len()"),
			(abi::Lent::Bytes, Mutability::Mut) => ("v.as_mut_ptr().cast_const().cast()", "v.len()"),
		};
		let made = match (lent, m) {
			(_, Mutability::Mut) => format!("rt::Ref::new_mut(p, n, &[{lends}], true)"),
			(abi::Lent::Object(i), Mutability::Not) if !objects[i].sync => {
				// Acting as the thread that made it, where its lenders are `Send` and none
				// is `Sync`, so their locks keep it on one thread.
				let send = lenders.iter().all(|(_, sync, _)| !sync);
				format!("rt::Ref::new_local(p, n, &[{lends}], {send})")
			}
			_ => format!("rt::Ref::new(p, n, &[{lends}])"),
		};
		// A `str` crosses as a `std_str_ref`, UTF-8 as Rust's `&str` is.
		let (carrier, made) = match &function.ok {
			Type::Ref(_, inner) if **inner == Type::Str => ("rt::StrRef", format!("rt::StrRef {{ bytes: {made} }}")),
			_ => ("rt::Ref", made),
		};
		let made = format!("let n: usize = {len};\n\tlet p: *const ::std::ffi::c_void = {ptr};\n\t{made}");
		match &function.err {
			None => format!("let v = result;\n\t{made}"),
			Some(err) => {
				let error = match err {
					Type::Unit => "Err(()) => false".to_string(),
					err => format!(
						"Err(e) => {{\n\t\t\tunsafe {{ rt::write::<{}>(err.cast(), || {}) }};\n\t\t\tfalse\n\t\t}}",
						rs(&self.abi.ty(err)),
						self.lower(err, "e")
					),
				};
				format!(
					"match result {{\n\t\tOk(v) => {{\n\t\t\tlet made = {{ {made} }};\n\t\t\tunsafe {{ rt::write::<{carrier}>(out.cast(), || made) }};\n\t\t\ttrue\n\t\t}}\n\t\t{error},\n\t}}"
				)
			}
		}
	}

	/// Whether a call of `function` ends a value of object `i` it takes by value at its top:
	/// none of the value's lifetimes names anything else in its signature, so the value, and
	/// any exclusive lend it holds, cannot outlive a synchronous call.
	fn ends(&self, function: &Function, i: usize) -> bool {
		self.abi.held[i] && !function.ties && !function.future && function.access == Access::Call
	}

	/// An argument of object `i` taken by value from its handle `c`, which may hold an
	/// exclusive lend, as [`Self::arg`] makes one: the call it moves into gives the lend back
	/// once it returns, as `end` does.
	fn ending(&self, i: usize, c: &str, local: &str) -> (String, String, String) {
		let reserve = self.checked(&format!(
			"unsafe {{ rt::Object::<{}>::reserve_ending({c}, takes, w) }}",
			self.object_path(i)
		)) + ";";
		self.reserved.set(true);
		let lifted = self.lift(&Type::Object(i), c, "true");
		self.reserved.set(false);
		(reserve, format!("let {local} = {lifted};"), local.to_string())
	}

	/// The check that object `i`'s handle `c` holds no exclusive lend, for a call whose
	/// signature would carry its borrow past the value.
	fn unheld(&self, i: usize, c: &str) -> String {
		self.checked(&format!(
			"unsafe {{ rt::Object::<{}>::unheld({c}, w) }}",
			self.object_path(i)
		)) + ";"
	}

	/// The thread the first present value that is not `Send` in the C value `e` of `ty`
	/// stays on, its own handle or one nested in its records, enums, lists, and tuples, as
	/// an `Option<&rt::Thread>` read before any lift: nothing if `ty` holds none. A list's
	/// items are read with `w`, as its lift reads them.
	fn home(&self, ty: &Type, e: &str) -> Option<String> {
		if !self.abi.unsent(ty) {
			return None;
		}
		match ty {
			Type::Object(i) => Some(owner(&self.object_path(*i), e)),
			// A borrowed or boxed value crosses as the value does.
			Type::Ref(_, inner) | Type::Box(inner) | Type::Arc(inner) => self.home(inner, e),
			Type::Result(ok, err) => {
				let ok = self.home(ok, &format!("{e}.value"));
				let err = self.home(err, &format!("{e}.error"));
				(ok.is_some() || err.is_some()).then(|| {
					format!(
						"if {e}.ok {{ {} }} else {{ {} }}",
						ok.unwrap_or_else(|| "None".to_string()),
						err.unwrap_or_else(|| "None".to_string())
					)
				})
			}
			Type::Option(inner) => match inner.base() {
				// A null handle holds none.
				Type::Object(_) => self.home(inner, e),
				// An absent list is read as `None` before its length, as its lift reads it.
				base if Abi::nullable(base) => {
					(self.home(inner, e)).map(|home| format!("if {e}.is_none() {{ None }} else {{ {home} }}"))
				}
				_ => (self.home(inner, &format!("{e}.value")))
					.map(|home| format!("if {e}.some {{ {home} }} else {{ None }}")),
			},
			Type::List(_, inner) => {
				(self.home(inner, "(*c)")).map(|home| format!("unsafe {{ {e}.items(w) }}.iter().find_map(|c| {home})"))
			}
			Type::Tuple(elements) => {
				let homes: Vec<String> = (elements.iter().enumerate())
					.filter_map(|(n, ty)| self.home(ty, &format!("{e}._{n}")))
					.collect();
				(!homes.is_empty()).then(|| first(&homes))
			}
			Type::Record(i) => Some(format!("home_{}(&{e}, w)", self.abi.record(*i))),
			Type::Enum(i) => Some(format!("home_{}(&{e}, w)", self.abi.enumeration(*i))),
			_ => None,
		}
	}
}

/// Where a `_ref` twin takes and returns `std_ref`s, as [`abi::Twin`] says.
struct TwinAt {
	receiver: Option<usize>,
	params: Vec<Option<abi::Lent>>,
	returns: Option<(Mutability, abi::Lent)>,
}

/// How a receiver borrows `self`.
fn receiver_mutability(receiver: Receiver) -> Mutability {
	match receiver {
		Receiver::Mut => Mutability::Mut,
		_ => Mutability::Not,
	}
}

/// A slot's setter, which [`Gen::function_as`] writes from a function taking what it sets.
struct Setter<'a> {
	sig: abi::Sig,
	/// The Rust type of the output it sets.
	output: String,
	/// The `Result` variant the value is, for a future of a `Result`.
	wrap: Option<&'a str>,
}

/// The body of a C function returning `ret`, which runs `body`, statements then the value
/// returned: if it takes `status`, as a closure whose failed check `?` returns, written
/// through `status`.
fn wrap(status: Option<&str>, ret: &str, body: &str) -> String {
	let Some(status) = status else {
		return body.to_string();
	};
	format!(
		"let checked = (|| -> ::std::result::Result<{ret}, rt::Status> {{\n\tOk({{\n\t{body}\n\t}})\n\t}})();\n\tmatch checked {{\n\t\tOk(v) => v,\n\t\tErr(s) => unsafe {{ rt::failed({status}, s, w) }},\n\t}}"
	)
}

/// The names of a C function's parameters, `name: type` each, as its arguments.
fn names(params: &[String]) -> String {
	let names: Vec<&str> = (params.iter())
		.map(|p| p.split_once(": ").map_or(p.as_str(), |(name, _)| name))
		.collect();
	names.join(", ")
}

/// The thread the value of object handle `handle`, held as `holder`, stays on, if it is
/// not null: an `Option<&rt::Thread>`.
fn owner(holder: &str, handle: &str) -> String {
	format!("unsafe {{ rt::Object::<{holder}>::owner({handle}) }}")
}

/// The first present of `homes`, each an `Option<&rt::Thread>`: `None` if there are none.
fn first(homes: &[String]) -> String {
	match homes.split_first() {
		Some((first, rest)) => rest
			.iter()
			.fold(first.clone(), |chain, next| format!("{chain}.or_else(|| {next})")),
		None => "None".to_string(),
	}
}

/// The statement that runs the C function `name` taking `params` on the first present of
/// `homes`, each the thread a value that is not `Send` it takes stays on, if that is
/// another thread, calling it again there and returning what it returns: so a call on a
/// value that is not `Send`, or on a record or enum holding one, from a binding with no
/// thread that stays put runs on the value's thread. Nothing if it takes no such value.
fn away(name: &str, params: &[String], homes: &[String], unwind: Option<&str>) -> String {
	if homes.is_empty() {
		return String::new();
	}
	format!(
		"if let Some(home) = {}.filter(|home| home.away()) {{\n\t\t{}\n\t\treturn unsafe {{ home.run(move || f({})) }};\n\t}}\n\t",
		first(homes),
		match unwind {
			Some(unwind) => callee(name, unwind, "\n\t\t"),
			None => format!("let f = {name};"),
		},
		names(params)
	)
}

/// `let f = ` the C function `name`, or under `kotlin` its body named in `unwind`, which the
/// JNI glue calls as `C-unwind`, so a Kotlin closure's failed check unwinds on through `f`
/// to the native method, on another thread if `f` runs on a home: lines joined by `indent`.
fn callee(name: &str, unwind: &str, indent: &str) -> String {
	format!(
		"#[cfg(feature = \"kotlin\")]{indent}let f = {unwind}_{name};{indent}#[cfg(not(feature = \"kotlin\"))]{indent}let f = {name};"
	)
}

/// The twin of the C function `name` taking `params` and returning `ret`, which runs it on
/// a home, a thread Rust owns, which the value that is not `Send` it makes stays on. When
/// one of `homes`, each an optional handle's, is present, it runs where that value stays
/// instead, as the function itself does. Either calls it as [`callee`] says, so a Kotlin
/// closure's failed check unwinds on to the native method.
fn homed(name: &str, params: &[String], ret: &str, homes: &[String], unwind: &str) -> String {
	let stem = crate::abi::stem(name);
	let args = names(params);
	let present = match homes.is_empty() {
		true => String::new(),
		// `w` names the call to a lift of a list or record its homes read.
		false => format!(
			"let w = \"{name}\";\n\tlet _ = w;\n\tif {}.is_some() {{\n\t\treturn unsafe {{ f({args}) }};\n\t}}\n\t",
			first(homes),
		),
	};
	format!(
		"#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {stem}_homed({}) -> {ret} {{\n\t{}\n\t{present}unsafe {{ rt::Thread::on_home(move || f({args})) }}\n}}\n",
		params.join(", "),
		callee(name, unwind, "\n\t"),
	)
}

/// What a function returns, owned: each reference or `Cow` at its top, in a returned
/// tuple, or a `Cow` in its `Option`, as what it owns, with the expression owning `v`, if
/// any is one.
fn owned(ok: &Type) -> (Type, Option<String>) {
	// What `v` owns of `ty`, and how: a reference's copy, or the string or bytes a `Cow`
	// crosses as, which may borrow too and is a move where it is already owned.
	fn one(ty: &Type, v: &str) -> Option<(Type, String)> {
		match ty {
			Type::Ref(_, inner) => Some((
				match &**inner {
					Type::Str => Type::String,
					Type::Slice => Type::Vec,
					Type::Path => Type::PathBuf,
					Type::List(Collection::Slice, item) => Type::List(Collection::Vec, item.clone()),
					inner => inner.clone(),
				},
				format!("::std::borrow::ToOwned::to_owned({v})"),
			)),
			Type::String => Some((Type::String, format!("::std::string::String::from({v})"))),
			Type::Vec => Some((Type::Vec, format!("::std::vec::Vec::<u8>::from({v})"))),
			Type::Option(inner) if matches!(**inner, Type::String | Type::Vec) => {
				let (ty, own) = one(inner, "v")?;
				Some((Type::Option(Box::new(ty)), format!("{v}.map(|v| {own})")))
			}
			_ => None,
		}
	}
	match ok {
		Type::Tuple(elements) if elements.iter().any(|e| one(e, "v").is_some()) => {
			let names: Vec<String> = (0..elements.len()).map(|n| format!("v{n}")).collect();
			let owned: Vec<(Type, String)> = (elements.iter().zip(&names))
				.map(|(e, n)| one(e, n).unwrap_or_else(|| (e.clone(), n.clone())))
				.collect();
			let ty = Type::Tuple(owned.iter().map(|(ty, _)| ty.clone()).collect());
			let own = format!(
				"{{ let ({},) = v; ({},) }}",
				names.join(", "),
				owned.iter().map(|(_, own)| own.as_str()).collect::<Vec<_>>().join(", ")
			);
			(ty, Some(own))
		}
		ok => match one(ok, "v") {
			Some((ty, own)) => (ty, Some(own)),
			None => (ok.clone(), None),
		},
	}
}

/// A path `canonicalize` spelled, verbatim on Windows, resolves to itself, below it a
/// directory not yet made.
#[test]
fn resolves_a_canonical_path() {
	let root = std::env::current_dir()
		.unwrap()
		.join(".tmp")
		.join(format!("resolve-{}", std::process::id()));
	std::fs::create_dir_all(&root).unwrap();
	let canonical = std::fs::canonicalize(&root).unwrap();
	let resolved = resolve(&canonical.join("out"));
	let _ = std::fs::remove_dir_all(&root);
	assert_eq!(resolved, Ok(canonical.join("out")));
}

#[test]
fn go_module_resolves_missing_parent() {
	struct RemoveOnDrop(PathBuf);
	impl Drop for RemoveOnDrop {
		fn drop(&mut self) {
			let _ = std::fs::remove_dir_all(&self.0);
		}
	}
	let root = std::env::current_dir()
		.unwrap()
		.join(".tmp")
		.join(format!("go-module-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&root);
	std::fs::create_dir_all(root.parent().unwrap()).unwrap();
	std::fs::create_dir(&root).unwrap();
	let _cleanup = RemoveOnDrop(root.clone());
	std::fs::write(root.join("go.mod"), "module example.com/lock\n\ngo 1.24\n").unwrap();
	let output = root.join("new/../bind");
	let found = go_module(&output, "lock").unwrap();
	assert_eq!(
		(found.module.as_str(), found.go_mod),
		("example.com/lock/bind/go", None)
	);
	assert!(!root.join("new").exists());
	assert!(!root.join("bind").exists());
	// One in the export's own form takes this checkout's std requirement, but keeps a newer
	// patch on its line, as a caller's pin of a fix; one requiring any other version is a
	// caller's, kept as it is.
	let std = crate::go::std_module();
	let ours = format!(
		"module example.com/bare\n\ngo 1.24\n\nrequire {std} {}\n",
		crate::go::std_version()
	);
	let newer = format!("module example.com/newer\n\ngo 1.24\n\nrequire {std} v{STD_ABI}.999.0\n");
	let other = format!("module example.com/other\n\ngo 1.24\n\nrequire {std} v{STD_ABI}.0.1\n");
	// One an export on std ABI 1 wrote moves to this checkout's module path.
	let earlier = format!(
		"module example.com/bare\n\ngo 1.24\n\nrequire {} v1.0.0\n",
		crate::go::std_module_of(1)
	);
	for (seed, want) in [
		("module example.com/bare\n\ngo 1.24\n", &ours),
		(&earlier, &ours),
		(&newer, &newer),
		(&other, &other),
	] {
		std::fs::create_dir_all(root.join("own/go")).unwrap();
		std::fs::write(root.join("own/go/go.mod"), seed).unwrap();
		assert_eq!(
			go_module(&root.join("own"), "lock").unwrap().go_mod.as_ref(),
			Some(want)
		);
	}
	let baseline = root.join("baseline.json");
	std::fs::write(&baseline, "{}").unwrap();
	let generated = Output {
		names: Default::default(),
		files: vec![],
		owned: Owned {
			stale: vec![output.join("go")],
			spared: vec![],
			obsolete: Vec::new(),
		},
	};
	assert!(generated.check_baseline(&baseline).is_ok());
	assert!(!root.join("new").exists());
	assert!(!root.join("bind").exists());
	#[cfg(unix)]
	{
		std::os::unix::fs::symlink(&root, root.join("alias")).unwrap();
		let generated = Output {
			owned: Owned {
				stale: vec![root.join("alias/new/..")],
				spared: vec![],
				obsolete: Vec::new(),
			},
			..generated
		};
		assert!(
			generated
				.check_baseline(&baseline)
				.unwrap_err()
				.contains("export replaces")
		);
		std::os::unix::fs::symlink(&baseline, root.join("baseline-link.json")).unwrap();
		assert!(generated.check_baseline(&root.join("baseline-link.json")).is_err());
	}
}

/// `expr` with each use of the local `name`, a reference, read through it as `(*name)`, so
/// what it lends borrows the referent rather than the local.
fn deref_local(expr: &str, name: &str) -> String {
	let ident = |c: char| c.is_alphanumeric() || c == '_';
	let mut out = String::new();
	let mut rest = expr;
	while let Some(at) = rest.find(name) {
		let (before, after) = (&rest[..at], &rest[at + name.len()..]);
		let whole = !before.ends_with(ident) && !after.starts_with(ident);
		out.push_str(before);
		match whole {
			true => out.push_str(&format!("(*{name})")),
			false => out.push_str(name),
		}
		rest = after;
	}
	out.push_str(rest);
	out
}

/// A second write of the same export keeps every file's mtime, and drops only the files in
/// the directories it owns that it no longer writes, with any directory that leaves empty.
#[test]
fn prunes_only_the_std_crate_rust2_ffi_wrote() {
	let root = std::env::current_dir()
		.unwrap()
		.join(".tmp")
		.join(format!("legacy-std-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&root);
	let left = |manifest: &str| {
		std::fs::create_dir_all(root.join("std/src")).unwrap();
		std::fs::write(root.join("std/Cargo.toml"), manifest).unwrap();
		std::fs::write(root.join("std/src/lib.rs"), "// lib").unwrap();
		Owned::of(&root, "p").prune(&HashSet::new()).unwrap();
		root.join("std/src/lib.rs").exists()
	};
	assert!(left("[package]\nname = \"mine\"\n"), "a consumer's own std/ went");
	// A consumer's link to a generated manifest kept elsewhere.
	#[cfg(unix)]
	{
		let shared = root.join("shared.toml");
		std::fs::write(&shared, format!("{LEGACY_STD}p.\n")).unwrap();
		std::fs::remove_file(root.join("std/Cargo.toml")).unwrap();
		std::os::unix::fs::symlink(&shared, root.join("std/Cargo.toml")).unwrap();
		Owned::of(&root, "p").prune(&HashSet::new()).unwrap();
		assert!(
			root.join("std/src/lib.rs").exists(),
			"a std/ whose manifest is a link went"
		);
		std::fs::remove_file(root.join("std/Cargo.toml")).unwrap();
	}
	assert!(
		!left(&format!("{LEGACY_STD}p.\n[package]\n")),
		"the std/ an earlier export wrote stays"
	);
	assert!(!root.join("std").exists(), "the emptied std/ stays");
	std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn rewrite_keeps_unchanged_files() {
	let root = std::env::current_dir()
		.unwrap()
		.join(".tmp")
		.join(format!("rewrite-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&root);
	let go = root.join("go");
	let output = |files: &[(&str, &str)]| Output {
		names: Default::default(),
		files: files
			.iter()
			.map(|(path, text)| (root.join(path), text.to_string()))
			.collect(),
		owned: Owned {
			stale: vec![go.clone()],
			spared: vec![go.join("staged.node")],
			obsolete: vec![
				(root.clone(), PathBuf::from("src/rt/old.rs")),
				(root.clone(), PathBuf::from("src/linked/old.rs")),
			],
		},
	};
	let first = [
		("Cargo.toml", "a"),
		("go/rt/rt.go", "rt"),
		("go/old/old.go", "old"),
		("go/old/deep/old.go", "old"),
	];
	output(&first).write().unwrap();
	std::fs::write(root.join("go/rt/stray.go"), "stray").unwrap();
	std::fs::write(go.join("staged.node"), "staged").unwrap();
	std::fs::write(root.join("kept.txt"), "kept").unwrap();
	std::fs::create_dir_all(root.join("src/rt")).unwrap();
	std::fs::write(root.join("src/rt/old.rs"), "old").unwrap();
	std::fs::write(root.join("src/mine.rs"), "mine").unwrap();
	// A link the consumer made out of the export, whose same-named file is not the export's.
	let outside = std::env::current_dir()
		.unwrap()
		.join(".tmp")
		.join(format!("rewrite-outside-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&outside);
	std::fs::create_dir_all(&outside).unwrap();
	std::fs::write(outside.join("old.rs"), "shared").unwrap();
	#[cfg(unix)]
	std::os::unix::fs::symlink(&outside, root.join("src/linked")).unwrap();
	// Set in the past, so a rewrite would move it.
	let past = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1 << 30);
	for path in ["Cargo.toml", "go/rt/rt.go"] {
		let file = std::fs::File::options().write(true).open(root.join(path)).unwrap();
		file.set_modified(past).unwrap();
	}
	let mtime = |path: &str| std::fs::metadata(root.join(path)).unwrap().modified().unwrap();
	output(&[("Cargo.toml", "a"), ("go/rt/rt.go", "rt"), ("go/new.go", "new")])
		.write()
		.unwrap();
	assert_eq!([mtime("Cargo.toml"), mtime("go/rt/rt.go")], [past, past]);
	assert_eq!(std::fs::read_to_string(root.join("go/new.go")).unwrap(), "new");
	assert!(!root.join("go/old").exists(), "an emptied directory stays");
	assert!(
		!root.join("go/rt/stray.go").exists(),
		"a file the export does not write stays"
	);
	assert!(
		root.join("kept.txt").exists(),
		"a file outside the export's directories went"
	);
	assert!(
		go.join("staged.node").exists(),
		"a spared file the consumer staged went"
	);
	assert!(
		!root.join("src/rt").exists(),
		"an obsolete file, or its emptied directory, stays"
	);
	assert!(root.join("src/mine.rs").exists(), "a file beside an obsolete one went");
	assert_eq!(
		std::fs::read_to_string(outside.join("old.rs")).unwrap(),
		"shared",
		"a file through a link out of the export went"
	);
	let _ = std::fs::remove_dir_all(&outside);
	std::fs::remove_file(go.join("staged.node")).unwrap();
	output(&[("Cargo.toml", "b")]).write().unwrap();
	assert_eq!(std::fs::read_to_string(root.join("Cargo.toml")).unwrap(), "b");
	assert!(!go.exists(), "the export's emptied directory stays");
	// A directory it owns that is a link goes as the link, leaving what it points to.
	#[cfg(unix)]
	{
		let elsewhere = root.join("elsewhere");
		std::fs::create_dir_all(&elsewhere).unwrap();
		std::fs::write(elsewhere.join("kept.go"), "kept").unwrap();
		std::os::unix::fs::symlink(&elsewhere, &go).unwrap();
		output(&[("go/rt/rt.go", "rt")]).write().unwrap();
		assert!(elsewhere.join("kept.go").exists(), "pruning followed a link");
		assert!(!go.is_symlink() && go.join("rt/rt.go").exists());
		// So does a changed file that is a link.
		std::fs::remove_file(go.join("rt/rt.go")).unwrap();
		std::os::unix::fs::symlink(elsewhere.join("kept.go"), go.join("rt/rt.go")).unwrap();
		output(&[("go/rt/rt.go", "rt")]).write().unwrap();
		assert_eq!(std::fs::read_to_string(elsewhere.join("kept.go")).unwrap(), "kept");
		assert!(!go.join("rt/rt.go").is_symlink());
		assert_eq!(std::fs::read_to_string(go.join("rt/rt.go")).unwrap(), "rt");
		// And a link left where a changed file is first written.
		std::os::unix::fs::symlink(elsewhere.join("kept.go"), root.join(".Cargo.toml.rust2-ffi")).unwrap();
		output(&[("Cargo.toml", "linked")]).write().unwrap();
		assert_eq!(std::fs::read_to_string(elsewhere.join("kept.go")).unwrap(), "kept");
		assert!(!root.join("Cargo.toml").is_symlink());
		assert_eq!(std::fs::read_to_string(root.join("Cargo.toml")).unwrap(), "linked");
	}
	// A hard link to a changed file keeps its content.
	let linked = root.join("linked.txt");
	std::fs::write(&linked, "kept").unwrap();
	std::fs::remove_file(root.join("Cargo.toml")).unwrap();
	std::fs::hard_link(&linked, root.join("Cargo.toml")).unwrap();
	output(&[("Cargo.toml", "c")]).write().unwrap();
	assert_eq!(std::fs::read_to_string(&linked).unwrap(), "kept");
	assert_eq!(std::fs::read_to_string(root.join("Cargo.toml")).unwrap(), "c");
	std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn relative_paths_climb_to_the_shared_directory() {
	let rel = |from: &str, to: &str| relative(Path::new(from), Path::new(to));
	assert_eq!(rel("/w/export", "/w/source/api").as_deref(), Some("../source/api"));
	assert_eq!(rel("/w/a/export", "/w/b/api").as_deref(), Some("../../b/api"));
	assert_eq!(rel("/w/export", "/w/export/api").as_deref(), Some("api"));
	assert_eq!(rel("/w/export", "/w").as_deref(), Some(".."));
	assert_eq!(rel("/w/export", "/w/export").as_deref(), Some("."));
	assert_eq!(rel("/export", "/api").as_deref(), Some("../api"));
	assert_eq!(lexical(Path::new("/w/./a/../export")), Path::new("/w/export"));
}

/// The runtime's patch moves with the export, whether the facade's or `RUST2_STD`'s.
#[cfg(unix)]
#[test]
fn runtime_patches_are_relative_to_the_export() {
	let paths = Paths {
		out: Some(PathBuf::from("/w/export")),
	};
	let patch = "[patch.crates-io]\nrust2-std = { path = \"/w/std\" }\n";
	let (table, checkout) = paths.patch(patch, None).unwrap();
	assert!(!checkout);
	assert!(table.contains("path = \"../std\""), "{table}");
	let (table, checkout) = paths.patch(&format!("checkout-runtime = true\n{patch}"), None).unwrap();
	assert!(checkout);
	assert!(table.contains("path = \"../std\""), "{table}");
	assert!(!table.contains("checkout-runtime"), "{table}");
}

#[cfg(windows)]
#[test]
fn relative_paths_stay_absolute_across_drives() {
	assert_eq!(relative(Path::new(r"C:\w\export"), Path::new(r"D:\w\api")), None);
	assert_eq!(
		relative(Path::new(r"C:\w\export"), Path::new(r"C:\w\api")).as_deref(),
		Some("../api")
	);
}

/// A manifest names each directory relative to the export, whatever the checkout's path,
/// and keeps the absolute one where a symlink in the export's own path would make `..`
/// mean something else to cargo than to the file system.
#[test]
fn manifest_paths_are_relative_to_the_export() {
	struct RemoveOnDrop(PathBuf);
	impl Drop for RemoveOnDrop {
		fn drop(&mut self) {
			let _ = std::fs::remove_dir_all(&self.0);
		}
	}
	let root = std::env::current_dir()
		.unwrap()
		.join(".tmp")
		.join(format!("manifest-paths-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&root);
	let _cleanup = RemoveOnDrop(root.clone());
	let (api, other) = (root.join("source/api"), root.join("source/other"));
	std::fs::create_dir_all(&api).unwrap();
	std::fs::create_dir_all(&other).unwrap();
	let paths = Paths::of(&root.join("export")).unwrap();
	assert_eq!(paths.to(&api).unwrap(), "../source/api");
	let mut table: toml::Table = format!(
		"[patch.crates-io]\nother = {{ path = {:?} }}\nremote = {{ git = \"https://example.com/r\", rev = \"abc\" }}\n\n[profile.release]\nlto = true\n",
		other.display().to_string()
	)
	.parse()
	.unwrap();
	paths.relocate(&mut table).unwrap();
	assert_eq!(
		toml::to_string(&table).unwrap(),
		"[patch.crates-io.other]\npath = \"../source/other\"\n\n[patch.crates-io.remote]\ngit = \"https://example.com/r\"\nrev = \"abc\"\n\n[profile.release]\nlto = true\n"
	);
	assert_eq!(
		paths
			.dependency(
				&format!("package = \"other\", path = {:?}", other.display().to_string()),
				true
			)
			.unwrap(),
		"{ default-features = false, package = \"other\", path = \"../source/other\" }"
	);
	assert_eq!(
		paths.dependency("package = \"x\", version = \"=1.0.0\"", true).unwrap(),
		"{ default-features = false, package = \"x\", version = \"=1.0.0\" }"
	);
	#[cfg(unix)]
	{
		let linked = root.join("linked");
		std::os::unix::fs::symlink(root.join("source"), &linked).unwrap();
		let paths = Paths::of(&linked.join("export")).unwrap();
		assert_eq!(paths.to(&api).unwrap(), api.display().to_string());
		// A directory keeps the spelling cargo names its package by.
		let paths = Paths::of(&root.join("export")).unwrap();
		assert_eq!(paths.to(&linked.join("api")).unwrap(), "../linked/api");
		let dotted = Paths::of(&root.join("source/../export")).unwrap();
		assert_eq!(dotted.to(&api).unwrap(), "../source/api");
	}
}

#[test]
fn unwinding_exports_each_c_function_under_c_abi_alone() {
	let lib = "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn api_a() {\n}\n#[unsafe(no_mangle)]\npub extern \"C\" fn api_b() {}\n";
	let out = unwinding(lib, "api_");
	assert!(!out.contains("#[unsafe(no_mangle)]\npub"), "{out}");
	assert_eq!(
		out.matches("#[cfg_attr(rust2_ffi_c_abi, unsafe(no_mangle))]\npub extern \"C\" fn api_b")
			.count(),
		1,
		"{out}"
	);
	assert!(out.contains("fn api_a(") && out.contains("export! {"), "{out}");
}

#[test]
fn exports_name_each_function_by_the_features_that_build_it() {
	let lib = "#[cfg(not(target_os = \"linux\"))]\n#[unsafe(no_mangle)]\n#[allow(unused_variables)]\npub unsafe extern \"C\" fn api_ü̈(a: u8) {\n}\n#[cfg(target_os = \"linux\")]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn api_ü̈(a: u8) {}\n#[unsafe(no_mangle)]\npub extern \"C\" fn api_buf_free() {\n\tapi::is_no_mangle()\n}\n#[cfg(feature = \"c\")]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn api_ref_bytes() {}\n#[cfg(feature = \"c\")]\n#[cfg(windows)]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn api_a_ref() {}\n";
	let python = "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn PyModExport__api() {}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn PyInit__api() {}\n";
	let jni = "#[unsafe(no_mangle)]\npub extern \"system\" fn Java_api() {}\n#[unsafe(no_mangle)]\npub extern \"C\" fn api_buf_free() {}\n";
	assert_eq!(
		exports(&[(lib, &[]), (python, &["python"]), (jni, &["kotlin"])]),
		"# Generated by rust2-ffi: each C function the crate exports, then the features any of which\n# builds it, none for every build that exports the C ABI, which `kotlin`, `python`, and\n# `node` alone do not; `web` builds only for wasm32, and `c` what only C calls.\nJava_api kotlin\nPyInit__api python\nPyModExport__api python\napi_a_ref c\napi_buf_free\napi_ref_bytes c\napi_ü̈\n"
	);
}

#[test]
#[should_panic(expected = "a C function")]
fn exports_refuse_a_no_mangle_they_cannot_name() {
	exports(&[("#[unsafe(no_mangle)]\npub static API: u8 = 0;\n", &[])]);
}

#[test]
#[should_panic(expected = "unindented")]
fn exports_refuse_an_indented_no_mangle() {
	exports(&[(
		"mod inner {\n\t#[unsafe(no_mangle)]\n\tpub extern \"C\" fn api_inner() {}\n}\n",
		&[],
	)]);
}
