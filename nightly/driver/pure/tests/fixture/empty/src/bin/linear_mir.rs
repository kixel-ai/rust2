//! Keep the discriminant and switch in separate blocks even if match lowering changes.
#![feature(core_intrinsics, custom_mir)]
#![allow(internal_features)]
// Exercise a finite field graph deeper than the crate's recursion limit.
#![recursion_limit = "8"]
use core::intrinsics::mir::*;

#[cfg_attr(rust_pure, rust_pure::linear)]
pub struct Token;

pub fn plain(_: std::sync::Mutex<Vec<Box<std::sync::Mutex<Vec<u8>>>>>) {}

#[custom_mir(dialect = "built")]
pub fn split(value: Option<Token>, flag: bool) -> Option<Token> {
	mir! {
		{
			let tag = Discriminant(value);
			match flag { true => test, _ => full }
		}
		test = {
			match tag { 0 => empty, _ => full }
		}
		full = {
			RET = Move(value);
			Return()
		}
		empty = {
			RET = const { None };
			Return()
		}
	}
}
fn main() {}
