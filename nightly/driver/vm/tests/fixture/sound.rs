fn sum(x: i8, y: i8) -> i8 {
	x + y
}

fn promoted() -> &'static i32 {
	&42
}

#[test]
fn arithmetic() {
	assert!(sum(-7, 6) == -1);
	assert!(*promoted() == 42);
}

#[test]
#[should_panic]
fn overflow() {
	sum(127, 1);
}
