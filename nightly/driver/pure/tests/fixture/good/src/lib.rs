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
