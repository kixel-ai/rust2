//! What the launcher and the driver both know of rust2-ts: a module of each, as the launcher
//! must not link the library, which links rustc.

use rust2_driver_launch::{Component, Driver};

/// Translation type-checks for this target: its 32-bit `usize` is what a JS number
/// holds exactly, and its `cfg`s are the browser's.
pub(crate) const TARGET: &str = "wasm32-unknown-unknown";

/// rust2-ts as its launcher runs it: std's sources check its MIR sysroot for [`TARGET`].
pub(crate) const DRIVER: Driver = Driver {
	tool: "rust2-ts",
	driver: "rust2-ts-driver",
	components: &[Component::RustSrc],
	sysroot: &[TARGET],
};
