//! `rust2-std`'s ABI: its version is `0.<ABI>.<patch>`, and `runtime/std/abi.txt` holds every
//! `#[repr(C)]` item it defines, as its source has them, without their docs. crates.io keeps
//! each release's `abi.txt`, which `release/std.py` refuses to change within one ABI number.
//! `UPDATE_EXPECT=1` writes it anew.

use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};

// Mounted rather than depended on: rust2-std is its own workspace on stable, which a path
// dependency inside this one would pull in as a member.
#[path = "../runtime/std/lib.rs"]
#[allow(dead_code, unused_imports, reason = "the test reads its ABI's values alone")]
#[allow(
	clippy::all,
	unexpected_cfgs,
	reason = "the runtime is linted, and its features declared, as the glue's crate"
)]
mod rust2_std;

fn runtime() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("runtime").join("std")
}

fn sources(dir: &Path, files: &mut Vec<PathBuf>) {
	for entry in std::fs::read_dir(dir).unwrap() {
		let entry = entry.unwrap();
		let path = entry.path();
		if entry.file_type().unwrap().is_dir() {
			sources(&path, files);
		} else if path.extension().is_some_and(|ext| ext == "rs") {
			files.push(path);
		}
	}
}

#[test]
fn abi_values() {
	use rust2_std::Status::*;
	use std::ops::Bound::{Excluded, Included, Unbounded};

	assert_eq!(rust2_std::ABI, 2);
	assert_eq!(
		[Moved, Exclusive, Borrowed, Thread, Lent, Outlived, NotSend].map(|status| status as i32),
		[1, 2, 3, 4, 5, 6, 7]
	);
	assert_eq!([rust2_std::PENDING, rust2_std::READY, rust2_std::ERROR], [0, 1, 2]);
	assert_eq!(
		[Unbounded, Included(0), Excluded(0)].map(|bound| rust2_std::Bound::lower(bound).kind),
		[0, 1, 2]
	);
}

#[test]
fn minor_is_abi() {
	let manifest: toml::Table = std::fs::read_to_string(runtime().join("Cargo.toml"))
		.unwrap()
		.parse()
		.unwrap();
	let version = manifest["package"]["version"].as_str().unwrap();
	let parts: Vec<u64> = version.split('.').map(|part| part.parse().unwrap()).collect();
	assert_eq!(
		parts[..2],
		[0, u64::from(rust2_std::ABI)],
		"rust2-std {version} is not 0.<ABI>.<patch>: bump the minor version with ABI"
	);
}

#[test]
fn layout() {
	let mut out = format!(
		"# The ABI of rust2-std: each #[repr(C)] item it defines, which ffi/tests/abi.rs renders\n\
		# from its source. Once crates.io holds a version of an ABI, a change to any bumps ABI and\n\
		# the crate's minor version.\nabi {}\n",
		rust2_std::ABI
	);
	let root = runtime();
	let mut files = Vec::new();
	sources(&root, &mut files);
	files.sort();
	for path in files {
		let file = path
			.strip_prefix(&root)
			.unwrap()
			.to_str()
			.unwrap()
			.replace(std::path::MAIN_SEPARATOR, "/");
		let source = std::fs::read_to_string(path).unwrap();
		let parsed = syn::parse_file(&source).unwrap_or_else(|err| panic!("parsing {file}: {err}"));
		let mut items = Vec::new();
		repr_c(&parsed.items, &mut items);
		for item in items {
			out.push_str(&format!("{file}: {item}\n"));
		}
	}
	let path = runtime().join("abi.txt");
	if std::env::var_os("UPDATE_EXPECT").is_some() {
		std::fs::write(&path, &out).unwrap();
	}
	let expected = std::fs::read_to_string(&path).unwrap_or_default();
	assert!(
		expected == out,
		"rust2-std's #[repr(C)] items are not runtime/std/abi.txt's: if they changed, bump ABI and \
		the crate's minor version if crates.io holds a version of this ABI, then write it anew with \
		UPDATE_EXPECT=1\n{out}"
	);
}

/// Each `#[repr(C)]` item among `items`, at any depth, rendered.
fn repr_c(items: &[syn::Item], out: &mut Vec<String>) {
	for item in items {
		let attrs = match item {
			syn::Item::Struct(s) => &s.attrs,
			syn::Item::Enum(e) => &e.attrs,
			syn::Item::Union(u) => &u.attrs,
			syn::Item::Mod(m) => {
				repr_c(m.content.as_ref().map_or(&[][..], |(_, items)| items), out);
				continue;
			}
			syn::Item::Fn(f) => {
				block(&f.block, out);
				continue;
			}
			syn::Item::Impl(i) => {
				for item in &i.items {
					if let syn::ImplItem::Fn(f) = item {
						block(&f.block, out);
					}
				}
				continue;
			}
			_ => continue,
		};
		let repr = attrs.iter().any(|a| match &a.meta {
			syn::Meta::List(list) if list.path.is_ident("repr") => {
				(list.tokens.clone().into_iter()).any(|t| matches!(t, TokenTree::Ident(i) if i == "C"))
			}
			_ => false,
		});
		if repr {
			let mut item = item.clone();
			let attrs = match &mut item {
				syn::Item::Struct(s) => &mut s.attrs,
				syn::Item::Enum(e) => &mut e.attrs,
				syn::Item::Union(u) => &mut u.attrs,
				_ => unreachable!(),
			};
			attrs.retain(|a| !a.path().is_ident("doc"));
			strip_docs(&mut item);
			let mut text = String::new();
			render(quote::ToTokens::to_token_stream(&item), &mut text);
			out.push(text.trim_end().to_string());
		}
	}
}

/// The items a function's body defines.
fn block(block: &syn::Block, out: &mut Vec<String>) {
	let items: Vec<syn::Item> = (block.stmts.iter())
		.filter_map(|stmt| match stmt {
			syn::Stmt::Item(item) => Some(item.clone()),
			_ => None,
		})
		.collect();
	repr_c(&items, out);
}

/// `item` without the docs of its fields and variants.
fn strip_docs(item: &mut syn::Item) {
	let fields = |fields: &mut syn::Fields| {
		for field in fields.iter_mut() {
			field.attrs.retain(|a| !a.path().is_ident("doc"));
		}
	};
	match item {
		syn::Item::Struct(s) => fields(&mut s.fields),
		syn::Item::Union(u) => {
			for field in u.fields.named.iter_mut() {
				field.attrs.retain(|a| !a.path().is_ident("doc"));
			}
		}
		syn::Item::Enum(e) => {
			for variant in e.variants.iter_mut() {
				variant.attrs.retain(|a| !a.path().is_ident("doc"));
				fields(&mut variant.fields);
			}
		}
		_ => {}
	}
}

/// `tokens`, each followed by one space, so the text depends on no formatter.
fn render(tokens: TokenStream, out: &mut String) {
	for token in tokens {
		match token {
			TokenTree::Group(group) => {
				let (open, close) = match group.delimiter() {
					Delimiter::Parenthesis => ("(", ")"),
					Delimiter::Brace => ("{", "}"),
					Delimiter::Bracket => ("[", "]"),
					Delimiter::None => ("", ""),
				};
				out.push_str(open);
				out.push(' ');
				render(group.stream(), out);
				out.push_str(close);
				out.push(' ');
			}
			token => {
				out.push_str(&token.to_string());
				out.push(' ');
			}
		}
	}
}
