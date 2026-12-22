use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasherDefault, DefaultHasher};
pub use std::time::Duration as Delay;
use std::time::Instant;

pub fn identity(x: Instant) -> Instant {
	x
}

pub fn length(bytes: &bytes::Bytes) -> usize {
	bytes.len()
}

pub fn compute(n: usize) -> usize {
	let mut v = Vec::with_capacity(n);
	v.push(n);
	let mut map = BTreeMap::new();
	map.insert(n, v.len());
	let mut seeded = HashMap::with_hasher(BuildHasherDefault::<DefaultHasher>::default());
	seeded.insert(n, v.len());
	map[&n] + seeded[&n]
}

pub trait Read {
	fn chunk(&self) -> u8;
}

pub fn decode<R: Read>(input: &R) -> u8 {
	helper(input)
}
fn helper<R: Read>(input: &R) -> u8 {
	input.chunk()
}

fn increment(x: usize) -> usize {
	x + 1
}
pub fn known(n: usize) -> usize {
	let f: fn(usize) -> usize = increment;
	f(n)
}

#[cfg_attr(rust_pure, allow(rust_pure::impure, reason = "audited register barrier"))]
pub fn barrier() {
	// SAFETY: empty template has no effects.
	unsafe { std::arch::asm!("") }
}

#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
#[cfg_attr(rust_pure, allow(rust_pure::impure, reason = "audited return"))]
#[unsafe(naked)]
pub extern "C" fn crypto() {
	std::arch::naked_asm!("ret");
}

pub fn compute_in_closure(value: u32) -> u32 {
	[value].into_iter().map(|x| x.wrapping_add(1)).sum()
}

pub fn first<I: IntoIterator>(items: I) -> Option<I::Item> {
	items.into_iter().next()
}

pub fn math(x: f64) -> f64 {
	x.sin() + x.sqrt()
}

fn read(f: &dyn Fn() -> usize) -> usize {
	f()
}
pub fn known_object() -> usize {
	read(&|| 2)
}

pub fn known_forwarded() -> usize {
	fn call(f: fn(usize) -> usize) -> usize {
		f(1)
	}
	call(increment)
}

#[cfg(target_arch = "aarch64")]
pub fn add(a: std::arch::aarch64::uint32x4_t, b: std::arch::aarch64::uint32x4_t) -> std::arch::aarch64::uint32x4_t {
	// SAFETY: NEON is part of the target baseline.
	unsafe { std::arch::aarch64::vaddq_u32(a, b) }
}

pub fn shared(value: &str) -> std::sync::Arc<str> {
	value.into()
}
pub fn pure_result(value: Result<u64, u64>) -> u64 {
	value.unwrap()
}

pub fn unknown(f: fn()) {
	f()
}
pub fn object(r: &dyn Read) {
	r.chunk();
}
pub fn owned(payload: bytes::Bytes) -> Result<bytes::Bytes, ()> {
	if payload.len() > 16 {
		return Err(());
	}
	Ok(payload)
}

pub fn forwarded(f: fn()) {
	fn call(f: fn()) {
		f()
	}
	call(|| {});
	call(f);
}
pub use clock::PureDefault;
pub type FxHashMap<K, V> = HashMap<K, V, BuildHasherDefault<DefaultHasher>>;

pub fn invoke<T>(f: &dyn Fn(&T), x: &T) {
	f(x)
}

#[derive(Debug)]
pub struct Frame(pub u64);
impl std::fmt::Display for Frame {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", self.0)
	}
}
pub fn render(frame: Frame) -> String {
	format!("{frame} {frame:?}")
}

pub fn repeated() {
	fn call(f: fn()) {
		f()
	}
	fn twice(f: fn()) {
		call(f);
		call(f)
	}
	static HOOK: fn() = || {};
	twice(HOOK)
}
impl Read for Frame {
	fn chunk(&self) -> u8 {
		1
	}
}
pub fn boxed() -> u8 {
	let r: Box<dyn Read> = Box::new(Frame(0));
	r.chunk()
}
pub fn hypot(x: f64, y: f32) -> f64 {
	x.hypot(1.) + y.hypot(1.) as f64
}

pub type Fixed = clock::Source<u8>;
pub const INCREMENT: fn(usize) -> usize = increment;

pub fn guarded(x: u32) -> Option<u32> {
	std::panic::catch_unwind(|| x.checked_mul(2).unwrap()).ok()
}
pub fn spin() {
	std::hint::spin_loop()
}

#[cfg_attr(rust_pure, allow(rust_pure::panic, reason = "audited dependency"))]
pub fn audited(bytes: &[u8]) -> u8 {
	bytes[0]
}

pub fn stated(bytes: &[u8]) -> u8 {
	#[cfg_attr(rust_pure, expect(rust_pure::bounds, reason = "audited statement"))]
	let byte = bytes[0];
	byte
}

pub fn halved(bytes: &[u8]) -> u8 {
	#[cfg_attr(rust_pure, allow(rust_pure::panic, reason = "audited statement"))]
	let byte = bytes[0];
	byte ^ bytes[1]
}

#[cfg(feature="linear")]
#[cfg_attr(rust_pure,rust_pure::linear)]
#[cfg_attr(feature = "copy", derive(Clone, Copy))]
pub struct Token;
#[cfg(feature="linear")]
#[cfg_attr(rust_pure,allow(rust_pure::linear,reason="protocol retire"))]
fn finish(_:Token){}
#[cfg(feature="linear")]
pub fn retire(t:Token){finish(t)}
#[cfg(feature="linear")]
pub fn broken(_:Token){}
#[cfg(feature="linear")]
pub fn forward(t:Token){broken(t)}

pub fn at(bytes: &[u8], i: usize) -> u8 {
	bytes[i]
}
