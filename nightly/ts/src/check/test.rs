use super::*;

#[test]
fn translated_diagnostic_uses_utf16_and_stays_in_its_item() {
	let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("src/check");
	let errors = tsrs_typecheck(&root, &[root.join("position.ts")]).unwrap();
	assert_eq!(errors.len(), 1);
	assert_eq!(errors[0].code, 2304);
	let position = errors[0].start_position.as_ref().unwrap();
	let target = Loc {
		file: 0,
		line: 3,
		col: 4,
	};
	let next = Loc { col: 6, ..target };
	let tokens = [(1, 7, target), (1, 9, next)];
	assert_eq!(position.source(&tokens, 1), Some(target));
	assert_eq!(position.source(&tokens[..1], 2), None);
}
