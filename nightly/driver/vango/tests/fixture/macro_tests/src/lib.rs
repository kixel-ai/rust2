//! A macro outside any test module that defines tests, which only the crate's own listing finds.

macro_rules! cases {
	($($name:ident: $value:expr,)*) => {
		$(
			#[test]
			fn $name() {
				assert!($value > 0);
			}
		)*
	};
}

cases! {
	one: 1,
	two: 2,
}
