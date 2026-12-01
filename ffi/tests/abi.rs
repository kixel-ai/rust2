//! `rust2-std`'s ABI: its version is `0.<ABI>.<patch>`, and `runtime/std/abi.txt` holds every
//! `#[repr(C)]` item it defines, as its source has them, without their docs. crates.io keeps
//! each release's `abi.txt`, which `release/std.py` refuses to change within one ABI number.
//! `UPDATE_EXPECT=1` writes it anew.

use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};

fn runtime() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("runtime").join("std")
}

fn parse(file: &str) -> syn::File {
	let source = std::fs::read_to_string(runtime().join(file)).unwrap();
	syn::parse_file(&source).unwrap_or_else(|err| panic!("parsing {file}: {err}"))
}

/// `ABI`, as lib.rs defines it.
fn abi() -> u64 {
	let lib = parse("lib.rs");
	let value = lib.items.iter().find_map(|item| match item {
		syn::Item::Const(c) if c.ident == "ABI" => Some(c.expr.clone()),
		_ => None,
	});
	match value.as_deref() {
		Some(syn::Expr::Lit(syn::ExprLit {
			lit: syn::Lit::Int(int),
			..
		})) => int.base10_parse().unwrap(),
		_ => panic!("lib.rs defines no integer ABI"),
	}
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
		[0, abi()],
		"rust2-std {version} is not 0.<ABI>.<patch>: bump the minor version with ABI"
	);
}

#[test]
fn layout() {
	let mut out = format!(
		"# The ABI of rust2-std: each #[repr(C)] item it defines, which ffi/tests/abi.rs renders\n\
		# from its source. A change to any bumps ABI and the crate's minor version.\nabi {}\n",
		abi()
	);
	let mut files: Vec<String> = std::fs::read_dir(runtime())
		.unwrap()
		.map(|entry| entry.unwrap().file_name().into_string().unwrap())
		.filter(|name| name.ends_with(".rs"))
		.collect();
	files.sort();
	for file in &files {
		let mut items = Vec::new();
		repr_c(&parse(file).items, &mut items);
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
		the crate's minor version, then write it anew with UPDATE_EXPECT=1\n{out}"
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
