//! `rust2-std`'s ABI: its version is `0.<ABI>.<patch>`, and `runtime/std/abi.txt` holds every
//! `#[repr(C)]` or `#[repr(<integer>)]` item it defines, without the fields of those in
//! `OPAQUE`, and every `pub` constant outside a function, an impl's included, with the private
//! ones in `WIRE`, as its source has them, without their docs. crates.io keeps each release's
//! `abi.txt`, which `release/std.py` refuses to change within one ABI number.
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

/// The `#[repr(C)]` types a library reads only through its own handles, whose fields no other
/// library or binding sees, by file and name, which the snapshot shows without fields.
const OPAQUE: [(&str, &str); 4] = [
	("future.rs", "Future"),
	("future.rs", "Typed"),
	("lend.rs", "Node"),
	("refs.rs", "Derived"),
];

/// The private constants a binding hard-codes, by file and name, which the snapshot holds
/// beside every `pub` one. A private constant apart from these is the runtime's own.
const WIRE: [(&str, &str); 10] = [
	// rt.dart's reading of a message posted to an isolate's port.
	("dart.rs", "WAKE"),
	("dart.rs", "DROP"),
	("dart.rs", "RUN"),
	// A `Bound`'s kinds.
	("lib.rs", "UNBOUNDED"),
	("lib.rs", "INCLUDED"),
	("lib.rs", "EXCLUDED"),
	// rt.ts's `u64Big` and `i64Big`, by their import's index.
	("node.rs", "WIDE"),
	// Whether a `u64` crosses to JavaScript as a number or as std.ts's `{ hi, lo }`.
	("node.rs", "MAX_SAFE"),
	// The tokens rt.node.ts takes in each block the addon hands it.
	("node.rs", "TOKENS"),
	// What rt.node.ts's `PROTOCOL` checks the addon's natives against.
	("node.rs", "PROTOCOL"),
];

#[test]
fn layout() {
	let mut out = format!(
		"# The ABI of rust2-std, which ffi/tests/abi.rs renders from its source: each #[repr(C)]\n\
		# or #[repr(<integer>)] item it defines, with private fields, and each pub constant outside\n\
		# a function, with the private ones a binding hard-codes. A type only its own library\n\
		# reads through a handle shows no fields. Once crates.io holds a version of an ABI, a\n\
		# change to any bumps ABI and the crate's minor version.\nabi {}\n",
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
		for item in snapshot(&file, &source).unwrap_or_else(|err| panic!("parsing {file}: {err}")) {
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
		"rust2-std's ABI is not runtime/std/abi.txt's: if it changed, bump ABI and \
		the crate's minor version if crates.io holds a version of this ABI, then write it anew with \
		UPDATE_EXPECT=1\n{out}"
	);
}

/// What `source`, the runtime's `file`, holds of the ABI, rendered.
fn snapshot(file: &str, source: &str) -> syn::Result<Vec<String>> {
	let parsed = syn::parse_file(source)?;
	let mut items = Vec::new();
	abi(file, &parsed.items, true, &mut items);
	Ok(items)
}

/// Whether the constant `name` of `file`, of visibility `vis`, is in the ABI.
fn wire(file: &str, vis: &syn::Visibility, name: &syn::Ident) -> bool {
	matches!(vis, syn::Visibility::Public(_)) || WIRE.contains(&(file, name.to_string().as_str()))
}

/// Each `#[repr(C)]` or `#[repr(<integer>)]` item among `items` of `file`, at any depth, and each
/// constant of the ABI among them or in their impls while `consts`, as it is outside functions,
/// rendered.
fn abi(file: &str, items: &[syn::Item], consts: bool, out: &mut Vec<String>) {
	for item in items {
		let attrs = match item {
			syn::Item::Struct(s) => &s.attrs,
			syn::Item::Enum(e) => &e.attrs,
			syn::Item::Union(u) => &u.attrs,
			syn::Item::Const(c) if consts && wire(file, &c.vis, &c.ident) => &c.attrs,
			syn::Item::Mod(m) => {
				abi(
					file,
					m.content.as_ref().map_or(&[][..], |(_, items)| items),
					consts,
					out,
				);
				continue;
			}
			syn::Item::Fn(f) => {
				block(file, &f.block, out);
				continue;
			}
			syn::Item::Impl(i) => {
				for item in &i.items {
					match item {
						syn::ImplItem::Fn(f) => block(file, &f.block, out),
						// An impl's constant, such as a C type's `NONE`, may be a value a
						// binding hard-codes, under its type's name.
						syn::ImplItem::Const(c) if consts && wire(file, &c.vis, &c.ident) => {
							let mut c = c.clone();
							c.attrs.retain(|a| !a.path().is_ident("doc"));
							let mut text = String::new();
							render(quote::ToTokens::to_token_stream(&i.self_ty), &mut text);
							text.push_str(":: ");
							render(quote::ToTokens::to_token_stream(&c), &mut text);
							out.push(text.trim_end().to_string());
						}
						_ => {}
					}
				}
				continue;
			}
			_ => continue,
		};
		let repr = attrs.iter().any(|a| match &a.meta {
			syn::Meta::List(list) if list.path.is_ident("repr") => (list.tokens.clone().into_iter())
				.any(|t| matches!(t, TokenTree::Ident(i) if REPRS.contains(&i.to_string().as_str()))),
			_ => false,
		});
		if repr || matches!(item, syn::Item::Const(_)) {
			let mut item = item.clone();
			let attrs = match &mut item {
				syn::Item::Struct(s) => &mut s.attrs,
				syn::Item::Enum(e) => &mut e.attrs,
				syn::Item::Union(u) => &mut u.attrs,
				syn::Item::Const(c) => &mut c.attrs,
				_ => unreachable!(),
			};
			attrs.retain(|a| !a.path().is_ident("doc"));
			strip_docs(&mut item);
			if let syn::Item::Struct(s) = &mut item
				&& OPAQUE.contains(&(file, s.ident.to_string().as_str()))
			{
				s.fields = syn::Fields::Unit;
				s.semi_token = Some(Default::default());
			}
			let mut text = String::new();
			render(quote::ToTokens::to_token_stream(&item), &mut text);
			out.push(text.trim_end().to_string());
		}
	}
}

/// The `repr`s that fix a type's layout or an enum's discriminants.
const REPRS: [&str; 13] = [
	"C", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
];

/// The types a function's body defines; its constants are its own.
fn block(file: &str, block: &syn::Block, out: &mut Vec<String>) {
	let items: Vec<syn::Item> = (block.stmts.iter())
		.filter_map(|stmt| match stmt {
			syn::Stmt::Item(item) => Some(item.clone()),
			_ => None,
		})
		.collect();
	abi(file, &items, false, out);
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

/// Whether the snapshot of `before` differs from `after`'s, each as the runtime's `file`.
fn changes_in(file: &str, before: &str, after: &str) -> bool {
	snapshot(file, before).unwrap() != snapshot(file, after).unwrap()
}

/// Whether the snapshot of `before` differs from `after`'s, each as `lib.rs`.
fn changes(before: &str, after: &str) -> bool {
	changes_in("lib.rs", before, after)
}

#[test]
fn snapshot_sees_a_discriminant() {
	assert!(changes(
		"#[repr(i32)] pub enum Status { Moved = 1, Exclusive = 2 }",
		"#[repr(i32)] pub enum Status { Moved = 1, Exclusive = 3 }",
	));
}

#[test]
fn snapshot_sees_a_constant() {
	// A private one a binding hard-codes, and any `pub` one, but no other private one.
	assert!(changes_in("dart.rs", "const WAKE: i64 = 0;", "const WAKE: i64 = 4;"));
	assert!(!changes("const WAKE: i64 = 0;", "const WAKE: i64 = 4;"));
	assert!(!changes_in("node.rs", "const SPIN: u64 = 20;", "const SPIN: u64 = 50;"));
	assert!(changes(
		"pub mod dart { pub const RUN: i64 = 2; }",
		"pub mod dart { pub const RUN: i64 = 3; }"
	));
	// A function's own constants are its own.
	assert!(!changes(
		"fn f() { const FLAGS: i32 = 1; }",
		"fn f() { const FLAGS: i32 = 2; }"
	));
	// An impl's count, as the sentinel `Buf::NONE` crosses the ABI.
	assert!(changes(
		"impl Buf { pub const NONE: Self = Self { len: 0 }; }",
		"impl Buf { pub const NONE: Self = Self { len: 1 }; }",
	));
}

#[test]
fn snapshot_sees_a_private_field_of_a_shared_type() {
	assert!(changes(
		"#[repr(C)] struct Owner { vtable: &'static Vtable, bytes: Bytes }",
		"#[repr(C)] struct Owner { vtable: &'static Vtable, bytes: Vec<u8> }",
	));
	assert!(changes(
		"#[repr(C)] pub struct Buf { pub ptr: *const u8, len: usize }",
		"#[repr(C)] pub struct Buf { pub ptr: *const u8, len: u32 }",
	));
}

#[test]
fn snapshot_skips_the_fields_of_a_handle_only_type() {
	assert!(!changes_in(
		"future.rs",
		"#[repr(C)] pub struct Future { poll: fn(), polling: AtomicBool }",
		"#[repr(C)] pub struct Future { poll: fn(), polling: AtomicBool, owner: Option<Arc<Thread>> }",
	));
	// Only future.rs's: a type of that name elsewhere shows its fields.
	assert!(changes(
		"#[repr(C)] pub struct Future { poll: fn(), polling: AtomicBool }",
		"#[repr(C)] pub struct Future { poll: fn(), polling: AtomicBool, owner: Option<Arc<Thread>> }",
	));
	assert!(changes_in(
		"future.rs",
		"#[repr(C)] pub struct Future { poll: fn() }",
		"#[repr(C)] pub struct Future<T> { poll: fn(T) }"
	));
}

#[test]
fn snapshot_skips_docs() {
	assert!(!changes(
		"#[repr(i32)] pub enum Status { Moved = 1 } pub const A: i32 = 0;",
		"/// Why.\n#[repr(i32)] pub enum Status { /// Moved.\nMoved = 1 } /// A.\npub const A: i32 = 0;",
	));
}
