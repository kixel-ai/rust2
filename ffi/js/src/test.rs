use super::javascript::emit;
use super::*;

#[test]
fn strips_and_rewrites() {
	let ts = "// Generated.\n\nimport * as rt from \"./rt.ts\";\nimport type { A } from \"./A.ts\";\n\n/** Doc. */\nexport function f(a: A, n: number): rt.u64 {\n\treturn rt.u64(n as number);\n}\n";
	let (js, dts) = emit("f.ts", ts).unwrap();
	assert_eq!(
		js,
		"// Generated.\n\nimport * as rt from \"./rt.js\";\n/** Doc. */\nexport function f(a, n) {\n\treturn rt.u64(n);\n}\n"
	);
	assert!(dts.starts_with("// Generated.\n"), "{dts}");
	assert!(dts.contains("import * as rt from \"./rt.js\";"), "{dts}");
	assert!(dts.contains("import type { A } from \"./A.js\";"), "{dts}");
	assert!(
		dts.contains("export declare function f(a: A, n: number): rt.u64;"),
		"{dts}"
	);
}

#[test]
fn refuses_an_inferred_export() {
	let err = emit("g.ts", "declare function f(): number;\nexport const g = f();\n").unwrap_err();
	assert!(err.contains("g.ts"), "{err}");
}

/// The glue contract is every file's: the same files seal alike, and a change to any one,
/// or to a runtime, seals otherwise, each file holding the same hex digits.
#[test]
fn seal_hashes_every_file() {
	let sealed = |ts: &str, rust: &str, runtime: &str| {
		let mut files = vec![("index.ts".to_string(), format!("glue: 0x{GLUE}n; {ts}"))];
		let mut glue = format!("0x{GLUE} {rust}");
		seal(7, &mut files, &mut glue, &[runtime]);
		let hex = glue[2..18].to_string();
		assert!(hex.bytes().all(|b| b.is_ascii_hexdigit()), "{glue}");
		assert_eq!(files[0].1, format!("glue: 0x{hex}n; {ts}"));
		hex
	};
	let base = sealed("a", "b", "c");
	assert_eq!(base, sealed("a", "b", "c"));
	for other in [sealed("a2", "b", "c"), sealed("a", "b2", "c"), sealed("a", "b", "c2")] {
		assert_ne!(base, other);
	}
}

/// The bindings' peer range, `^0.<ABI>.<patch>`, admits only the runtime's ABI.
#[test]
fn std_version_is_on_the_abi_line() {
	let version = std_version("web");
	let minor = version.strip_prefix("0.").and_then(|rest| rest.split('.').next());
	assert_eq!(minor, Some(rust2_c::glue::STD_ABI.to_string().as_str()), "{version}");
}

/// A field or parameter named as a namespace imports nothing; a member read imports it.
#[test]
fn imports_follow_member_reads() {
	assert_eq!(
		module_imports("type Rgb = { r: number; g: number };\nfunction f(rt: number) {}"),
		""
	);
	assert_eq!(
		module_imports("return g.f(rt.alloc(4, 4));"),
		"import * as rt from \"./rt.ts\";\nimport * as g from \"./glue.ts\";\n"
	);
	assert!(!uses("x.rt.y", "rt."));
	assert_eq!(
		module_imports("let v: std.u64 = 0;"),
		"import * as std from \"@rust2/std\";\n"
	);
}

fn fields(names: &[&str]) -> Vec<rust2_ir::ir::Field> {
	(names.iter())
		.map(|name| rust2_ir::ir::Field {
			name: name.to_string(),
			docs: String::new(),
			deprecated: None,
			ty: Type::Unit,
		})
		.collect()
}

/// A variant's field named `tag` keeps clear of the tag naming the variant, and fields
/// alike in camel case keep apart.
#[test]
fn field_names_distinct() {
	assert_eq!(variant_fields(&fields(&["tag", "tag_name"])), ["tag$", "tagName"]);
	assert_eq!(field_names(&fields(&["tag", "foo", "foo_"])), ["tag", "foo", "foo2"]);
}

/// A constant named `URL` keeps clear of the global `load` constructs.
#[test]
fn constant_url() {
	assert_eq!(constant_local("URL"), "URL$");
	assert_eq!(constant_local("LIMIT"), "LIMIT");
}

#[test]
fn emits_std_declarations() {
	let (js, dts) = emit("std.ts", STD).unwrap();
	assert!(dts.contains("export interface Ref<out T>"), "{dts}");
	assert!(
		dts.contains("export interface RefMut<in out T> extends Ref<T>"),
		"{dts}"
	);
	assert!(
		dts.contains("export interface Owned<in out T> extends RefMut<T>"),
		"{dts}"
	);
	assert!(
		dts.contains("export interface ReadonlyBytes extends Slice<Tagged<number, \"u8\">>"),
		"{dts}"
	);
	assert!(dts.contains("export interface StrRef extends Ref<str>"), "{dts}");
	assert!(dts.contains("export type DeepReadonly<T>"), "{dts}");
	assert!(js.contains("export function copyBytes"), "{js}");
}
