//! rust2-c: the C ABI every rust2-ffi binding shares, on stable Rust. [`abi`] decides each
//! item's C name and signature once, [`header`] writes the C header from it, and [`glue`] the
//! Rust crate of `extern "C"` functions that defines what the header declares. Every
//! language's generator reads the same [`abi::Abi`], tests targets through [`gate`], renders
//! docs through [`doc`], and records its names under the lock's [`keys`].

pub mod abi;
pub mod doc;
pub mod gate;
pub mod glue;
pub mod header;
pub mod keys;

use rust2_ir::ir;
