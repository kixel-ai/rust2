pub fn id(n: u32) -> u32 {
	n
}

#[cfg_attr(all(rust_pure, feature = "invalid"), rust_pure::pur)]
pub fn typo() {}

#[cfg_attr(all(rust_pure, feature = "invalid"), rust_pure::pure)]
pub struct Misplaced;

#[cfg_attr(all(rust_pure, feature = "invalid"), allow(rust_pure::impure, reason = "misplaced"))]
impl Misplaced {}

#[cfg_attr(all(rust_pure, feature = "invalid"), allow(rust_pure::impur, reason = "typo"))]
pub fn misspelled() {}
