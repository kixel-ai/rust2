//! The probe generator against `web_abi.mjs`'s output, which wrote each `.probes.ts` from the
//! `.d.ts` beside it with `@babel/parser` 8.1.3 before oxc replaced it.

use rust2_pack::web::probes;

macro_rules! parity {
	($($name:ident),* $(,)?) => {$(
		#[test]
		fn $name() {
			let declarations = include_str!(concat!("web/", stringify!($name), ".d.ts"));
			let expected = include_str!(concat!("web/", stringify!($name), ".probes.ts"));
			assert_eq!(probes(declarations).unwrap(), expected);
		}
	)*};
}

// `std` is ffi/release/std/web.d.ts as the record held it then, `shapes` every declaration form
// the generator reads, and the rest the inputs of the compatibility tests.
parity!(std, shapes, brand, place, read);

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
