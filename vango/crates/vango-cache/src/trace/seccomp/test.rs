use super::{Effect, SYSCALLS};

#[test]
fn fchmodat2_is_a_directory_relative_write() {
	let entry = SYSCALLS.iter().find(|(number, _)| *number == 452);
	assert!(matches!(entry, Some((_, Effect::WriteAt))));
}
