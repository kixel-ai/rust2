use super::*;

#[test]
fn overwrite_invalidates_displaced_fields_but_keeps_borrows_alive() {
	let mut arena = Arena::new();
	let owner = arena.alloc(None);
	let borrowed = arena.alloc(Some(Value::Bits(42)));
	for _ in 0..10 {
		let field = arena.alloc(Some(Value::Ref(borrowed)));
		let nested = arena.alloc(Some(Value::Fields(vec![field])));
		arena.store(owner, Value::Fields(vec![nested])).unwrap();
		arena.store(owner, Value::Fields(vec![])).unwrap();
		assert!(matches!(arena.read(nested), Err(Trap::DanglingRef)));
		assert!(matches!(arena.read(field), Err(Trap::DanglingRef)));
		assert!(matches!(arena.read(borrowed), Ok(Value::Bits(42))));
	}
}
