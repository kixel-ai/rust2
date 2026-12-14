pub fn id(n: u32) -> u32 {
	n
}

#[cfg_attr(all(rust_pure, feature = "invalid"), rust_pure::pur)]
pub fn typo() {}

#[cfg_attr(all(rust_pure, feature = "invalid"), rust_pure::pure)]
pub struct Misplaced;
