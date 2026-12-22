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
#[cfg_attr(rust_pure, deny(rust_pure::panic))]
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

/// LLVM clears the slice beside an index that stays.
#[cfg(feature = "guard")]
pub fn beside(bytes: &[u8], at: usize) -> Option<(&[u8], u8)> {
	#[cfg_attr(rust_pure, expect(rust_pure::bounds, reason = "the caller checks at"))]
	let byte = bytes[at];
	if bytes.len() >= 4 { Some((&bytes[..4], byte)) } else { None }
}

#[cfg(feature = "panics")]
#[cfg_attr(rust_pure, deny(rust_pure::panic))]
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
#[cfg_attr(rust_pure, deny(rust_pure::panic))]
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

#[cfg_attr(all(rust_pure, feature = "invalid"), rust_pure::no_panic)]
pub fn removed() {}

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

#[cfg(feature = "heap")]
pub mod heap;
#[cfg(feature = "resources")]
pub mod resources;
#[cfg(feature = "violations")]
pub mod violations;

#[cfg(feature = "panics")]
pub fn several(bytes: &[u8], i: usize, n: u32) -> (u8, u8, u32, u32) {
	if i == 7 {
		panic!("seven");
	}
	(bytes[i], bytes[4], n + 1, 10 / n)
}

#[cfg(feature = "panics")]
pub fn sliced(bytes: &[u8], end: usize) -> &[u8] {
	&bytes[..end]
}

#[cfg(feature = "panics")]
pub fn partial(bytes: &[u8], i: usize) -> Option<(u8, u8)> {
	if bytes.is_empty() {
		None
	} else {
		Some((bytes[0], bytes[i]))
	}
}

#[cfg(feature = "panics")]
pub fn alternatives(i: usize) {
	if i == 1 {
		panic!("first");
	}
	if i == 2 {
		panic!("second");
	}
}

#[cfg(feature = "panics")]
pub fn pair(a: Option<u8>, b: Option<u8>) -> (u8, u8) {
	(a.unwrap(), b.unwrap())
}

#[cfg(feature = "panics")]
pub fn string(text: &str, end: usize) -> &str {
	&text[..end]
}

#[cfg(feature = "panics")]
pub fn strict(n: u8) -> u8 {
	n.strict_add(1)
}

#[cfg(feature = "panics")]
pub fn generated(n: u8) -> u8 {
	macro_rules! increment {
		() => {
			n + 1
		};
	}
	increment!()
}

#[cfg(feature = "panics")]
pub fn comparisons(a: u8, b: u8) {
	assert_eq!(a, 3);
	assert_eq!(b, 4);
}

#[cfg(feature = "levels")]
pub mod levels;
#[cfg(feature = "linear")]
pub mod linear;
#[cfg(feature = "promises")]
pub mod promises;
#[cfg(feature = "unfulfilled")]
pub mod unfulfilled;

#[cfg(feature = "invalid")]
pub trait Sink {
	#[cfg_attr(rust_pure, allow(rust_pure::linear, reason = "no body to audit"))]
	fn consume(self);
}

#[cfg(feature = "guard")]
#[inline]
pub fn hinted(bytes: &[u8]) -> Option<u8> {
	if bytes.is_empty() { None } else { Some(bytes[0]) }
}

#[cfg(feature = "guard")]
#[inline(always)]
pub fn forced(bytes: &[u8]) -> Option<u8> {
	if bytes.is_empty() { None } else { Some(bytes[0]) }
}

// Small enough for rustc to inline across crates by itself once optimizing.
#[cfg(feature = "guard")]
pub fn leaf(bytes: &[u8]) -> Option<u8> {
	if bytes.is_empty() { None } else { Some(bytes[0]) }
}
