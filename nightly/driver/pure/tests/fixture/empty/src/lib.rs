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

#[cfg(feature = "parsers")]
#[cfg_attr(rust_pure, rust_pure::no_panic)]
pub fn checked(bytes: &[u8], shift: u32) -> Option<u32> {
	let (prefix, _) = bytes.split_at_checked(4)?;
	u32::from(*prefix.get(1)?).checked_shl(shift)
}

#[cfg(feature = "parsers")]
#[cfg_attr(rust_pure, allow(rust_pure::panic, reason = "caller validates length"))]
pub fn audited(bytes: &[u8]) -> u8 {
	bytes[0]
}

#[cfg(feature = "guard")]
pub fn guarded(bytes: &[u8]) -> Option<&[u8]> {
	if bytes.len() >= 4 { Some(&bytes[..4]) } else { None }
}

#[cfg(feature = "panics")]
#[cfg_attr(rust_pure, rust_pure::no_panic)]
pub fn decode(bytes: &[u8]) -> u8 {
	first(bytes)
}

#[cfg(feature = "panics")]
fn first(bytes: &[u8]) -> u8 {
	bytes[0]
}

#[cfg(feature = "panics")]
pub fn overflow(n: u32) -> u32 {
	n + 1
}

#[cfg(feature = "panics")]
pub fn unwrap(value: Option<u8>) -> u8 {
	value.unwrap()
}

#[cfg(feature = "item")]
#[cfg_attr(rust_pure, rust_pure::no_panic(llvm))]
pub fn prefix(bytes: &[u8]) -> Option<u8> {
	if bytes.is_empty() { None } else { Some(bytes[0]) }
}

#[cfg(feature = "panics")]
pub fn divide(n: u32) -> u32 {
	10 / n
}

#[cfg(feature = "panics")]
pub fn explicit(n: usize) {
	panic!("bad length {n}")
}

#[cfg(feature = "panics")]
pub fn callback(f: fn()) {
	f()
}

#[cfg_attr(all(rust_pure, feature = "invalid"), rust_pure::no_panic(other))]
pub fn invalid_proof() {}

#[cfg_attr(all(rust_pure, feature = "invalid"), allow(rust_pure::panic))]
pub fn invalid_audit() {}

#[cfg(feature = "panics")]
pub fn deferred() -> impl Fn() -> u8 {
	|| panic!("later")
}

#[cfg(feature = "panics")]
pub fn capacity(n: usize) -> Vec<u8> {
	Vec::with_capacity(n)
}

#[cfg(feature = "panics")]
#[cfg_attr(rust_pure, allow(rust_pure::impure, reason = "purity only"))]
pub fn expect(value: Result<u8, ()>) -> u8 {
	value.expect("missing byte")
}

#[cfg(feature = "panics")]
pub fn via_helper(bytes: &[u8]) -> u8 {
	helper(bytes)
}

#[cfg(feature = "panics")]
#[inline(never)]
fn helper(bytes: &[u8]) -> u8 {
	bytes[1]
}

#[cfg(feature = "panics")]
#[unsafe(no_mangle)]
pub fn returned_pointer() -> fn(&[u8]) -> u8 {
	helper
}

#[cfg(feature = "panics")]
#[unsafe(no_mangle)]
pub fn returned_item(count: &mut usize) -> impl Fn(&[u8]) -> u8 {
	*count = count.wrapping_add(1);
	helper
}

#[cfg(feature = "panics")]
#[unsafe(no_mangle)]
pub fn mapped_item(bytes: &[u8]) -> impl Iterator<Item = u8> {
	bytes.chunks(2).map(helper)
}

#[cfg(feature = "panics")]
#[unsafe(no_mangle)]
pub fn callback_table() -> [fn(&[u8]) -> u8; 64] {
	const TABLE: [fn(&[u8]) -> u8; 64] = [helper; 64];
	TABLE
}

#[cfg(feature = "panics")]
#[unsafe(no_mangle)]
pub fn vtable_table() -> [&'static (dyn Fn(&[u8]) -> u8 + Sync); 64] {
	const TABLE: [&(dyn Fn(&[u8]) -> u8 + Sync); 64] = [&helper; 64];
	TABLE
}

#[cfg(feature = "resources")]
pub mod resources;
#[cfg(feature = "violations")]
pub mod violations;
