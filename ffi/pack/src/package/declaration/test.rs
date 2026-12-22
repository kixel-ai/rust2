use super::canonical;

#[test]
fn equivalences() {
	let original = canonical("export type { T as U } from './mod.ts';").unwrap();
	assert_eq!(
		original,
		canonical("import type * as M$ from './mod.js'; /** {@link M$.T} */ export type {T as U} from './mod.js';")
			.unwrap()
	);
	for changed in [
		"export {T as U} from './mod.js';",
		"export type {T as V} from './mod.js';",
		"export type {T as U} from './other.js';",
		"export type {T as U} from 'mod.ts';",
		"import type * as M$ from './mod.js'; export type {T as U} from './mod.js';",
	] {
		assert_ne!(original, canonical(changed).unwrap());
	}
	assert_ne!(
		canonical("export type T = './x.ts';").unwrap(),
		canonical("export type T = './x.js';").unwrap()
	);
	assert_ne!(
		canonical("export type T = 'a b';").unwrap(),
		canonical("export type T = 'ab';").unwrap()
	);
}

#[test]
fn documented_namespace_used_by_a_signature_is_retained() {
	let body = "/** {@link M$.T} */ export declare function f(): M$.T;";
	let a = canonical(&format!("import type * as M$ from './a.ts'; {body}")).unwrap();
	let b = canonical(&format!("import type * as M$ from './b.js'; {body}")).unwrap();
	assert_ne!(a, b);
}
