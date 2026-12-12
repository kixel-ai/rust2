//! The probe generator's text on `web/shapes.d.ts`, every declaration form it reads or skips.
//! `web_abi.mjs` wrote `shapes.probes.ts` with `@babel/parser` 8.1.3 before oxc replaced it, and
//! the oxc generator matched it, and the live record's, byte for byte;
//! `UPDATE_EXPECT=1` rewrites it after an intended change.

use rust2_pack::web::probes;

#[test]
fn shapes() {
	let generated = probes(include_str!("web/shapes.d.ts")).unwrap();
	if std::env::var_os("UPDATE_EXPECT").is_some() {
		let dir = std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
		std::fs::write(
			std::path::Path::new(&dir).join("tests/web/shapes.probes.ts"),
			&generated,
		)
		.unwrap();
	} else {
		assert_eq!(generated, include_str!("web/shapes.probes.ts"));
	}
}

#[test]
fn the_record_probes() {
	probes(include_str!("../../release/std/web.d.ts")).unwrap();
}

#[test]
fn an_unprobed_declaration_fails() {
	for (declarations, error) in [
		(
			"export declare const a: number, b: number;",
			"unsupported previous declaration: export declare const a: number, b: number;",
		),
		(
			"export default class A {}",
			"unsupported previous declaration: export default class A {}",
		),
		(
			"export { a } from \"./a\";",
			"unsupported previous declaration: export { a } from \"./a\";",
		),
		(
			"export declare enum E { A }",
			"unsupported previous declaration: export declare enum E { A }",
		),
		(
			"import { a } from \"./a\";",
			"unsupported previous declaration: import { a } from \"./a\";",
		),
		(
			"export declare function f({ a }: { a: number }): void;",
			"unsupported previous parameter: { a }: { a: number }",
		),
	] {
		assert_eq!(probes(declarations).unwrap_err().to_string(), error);
	}
	assert!(
		probes("export declare function (")
			.unwrap_err()
			.to_string()
			.starts_with("the previous declarations do not parse")
	);
}
