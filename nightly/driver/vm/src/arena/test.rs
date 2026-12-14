use super::*;

#[test]
fn alias_move_reinitialize_and_reuse() {
	let mut arena = Arena::new();
	let at = arena.alloc(Some(1));
	let alias = at;
	assert_eq!(arena.take(at), Ok(1));
	assert_eq!(arena.read(alias), Err(Trap::UseAfterMove));
	arena.replace(at, Some(2)).unwrap();
	assert_eq!(arena.read(alias), Ok(&2));
	assert_eq!(arena.end(at), Ok(Some(2)));
	let next = arena.alloc(Some(3));
	assert_eq!(arena.take(alias), Err(Trap::DanglingRef));
	assert_eq!(arena.end(at), Err(Trap::DanglingRef));
	assert_eq!(arena.read(next), Ok(&3));
}

#[test]
fn slice_outlives_mutation_then_owner() {
	let mut arena = Arena::new();
	let at = arena.alloc(Some(vec![1, 2]));
	let slice = arena.slice(at, 0, 1).unwrap();
	assert_eq!(arena.resolve(slice).unwrap()[slice.start..][..slice.len], [1]);
	arena.replace(at, Some(vec![1, 2, 3])).unwrap();
	assert_eq!(arena.resolve(slice), Err(Trap::StaleSlice));
	arena.end(at).unwrap();
	assert_eq!(arena.resolve(slice), Err(Trap::DanglingRef));
}
