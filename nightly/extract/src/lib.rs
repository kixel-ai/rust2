//! The nightly compiler half of rust2-ffi. Keep rustc alive to render every diagnostic.

#![feature(rustc_private)]

extern crate rustc_abi;
extern crate rustc_ast;
extern crate rustc_attr_ir;
extern crate rustc_attr_parsing;
extern crate rustc_crate_store;
extern crate rustc_data_structures;
extern crate rustc_driver;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_infer;
extern crate rustc_interface;
extern crate rustc_lexer;
extern crate rustc_metadata;
extern crate rustc_middle;
extern crate rustc_parse;
extern crate rustc_resolve;
extern crate rustc_session;
extern crate rustc_span;
extern crate rustc_structures;
extern crate rustc_symbol_mangling;
extern crate rustc_trait_selection;

mod callback;
mod collect;
use rust2_ir::extract::config;
use rust2_ir::ir;
mod doc;
mod driver;
mod leaf;
mod span;
mod walked;
mod wasm;

pub use driver::run;
