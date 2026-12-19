//! Whether an edit to a Rust source file changes only what no other crate compiles: the bodies of
//! functions rustc codegens once, in the crate that defines them.
//!
//! A downstream crate compiles a copy of every generic, `#[inline]`, `const fn`, and `async fn`
//! item it uses, and its own code reads every signature, type, trait, and impl, so an edit to any
//! of those, or one that adds, removes, or reorders an item, is refused. So is an edit that moves
//! such an item: the copies carry its source positions, in panic locations and `line!()`. What is
//! left is the body of a function that is none of those, whose crate alone compiles it and whose
//! callers reach it by its symbol, so the splice's jump at its entry answers every one of them.
//!
//! A body may hold items of its own, and an `impl` among them is as visible as one outside, so a
//! changed body may declare no `impl` and no macro, and may invoke only macros known to expand to
//! expressions with inspectable arguments and a proven standard library origin.

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
};

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use syn::{
	Attribute, Block, File, GenericParam, Generics, ImplItem, Item, Signature, Visibility,
	visit::{self, Visit},
};

/// Why an edit of a file is not one a splice answers.
pub type Refusal = String;

/// One definition the driver can cut at its original identifier. The baseline resolves
/// the module and the impl, even when several modules share a file or a method name.
#[derive(Debug)]
pub struct Target {
	pub line: usize,
	pub column: usize,
	pub name: String,
	pub shared: bool,
}

#[derive(Default)]
enum Changes {
	#[default]
	None,
	One(Target),
	Archive,
	Coverage(Edits),
}

/// Definitions in the original file. A moved span may affect every entry in
/// the range, including closures and monomorphizations, even without a body edit.
#[derive(Default)]
pub struct Edits {
	scope: Vec<String>,
	owner: Option<String>,
	pub bodies: Vec<Definition>,
	pub moved: Vec<std::ops::RangeInclusive<usize>>,
	pub tests: BTreeSet<String>,
}

pub struct Definition {
	pub path: String,
	pub lines: std::ops::RangeInclusive<usize>,
}

/// Compare independently of whether a splice could replace the old machine code.
pub fn edited(
	old: &str,
	new: &str,
	module: Vec<String>,
	sources: &[PathBuf],
	standard: bool,
) -> Result<Edits, Refusal> {
	let mut changes = Walk {
		changes: Changes::Coverage(Edits {
			scope: module,
			..Edits::default()
		}),
		..Walk::default()
	};
	walk(old, new, &mut changes, sources, standard)?;
	let Changes::Coverage(edits) = changes.changes else {
		unreachable!()
	};
	Ok(edits)
}

#[derive(Default)]
struct Walk {
	changes: Changes,
	bare: BTreeSet<String>,
	invoked: bool,
}

/// Compare a file's text as it was last compiled with its text now.
pub fn compare(old: &str, new: &str, sources: &[PathBuf], standard: bool) -> Result<Option<Target>, Refusal> {
	let mut changes = Walk::default();
	walk(old, new, &mut changes, sources, standard)?;
	Ok(match changes.changes {
		Changes::One(target) => Some(target),
		_ => None,
	})
}

fn walk(old: &str, new: &str, edits: &mut Walk, sources: &[PathBuf], standard: bool) -> Result<(), Refusal> {
	let old: File = syn::parse_file(old).map_err(|error| format!("its old text does not parse: {error}"))?;
	let new: File = syn::parse_file(new).map_err(|error| format!("it does not parse: {error}"))?;
	if old.shebang != new.shebang || !same_list(&old.attrs, &new.attrs) {
		return Err("changed its inner attributes".into());
	}
	items(&old.items, &new.items, edits)?;
	if edits.invoked && !standard {
		return Err("the standard library macro path is ambiguous".into());
	}
	if let Some(name) = edits.bare.first() {
		// A parent file can bring a macro into this module's textual scope. Only
		// pay for this scan when the edit relies on a prelude macro.
		let mut scope = Scope {
			names: &edits.bare,
			ambiguous: false,
		};
		scope.visit_file(&old);
		scope.visit_file(&new);
		for path in sources {
			if scope.ambiguous {
				break;
			}
			let text = fs::read_to_string(path).map_err(|e| format!("reading {}: {e}", path.display()))?;
			let file =
				syn::parse_file(&text).map_err(|e| format!("checking macro scope in {}: {e}", path.display()))?;
			scope.visit_file(&file);
		}
		if scope.ambiguous {
			return Err(format!("invokes `{name}!` in a potentially shadowed scope"));
		}
	}
	Ok(())
}

/// Why a changed file of the crate rooted at `root` is not one a splice compares as Rust, if it is
/// not, given `sources`, every file the crate's last compile read.
///
/// Only a module's text is compiled where it is. A file `include_str!` or `include_bytes!` reads is
/// data, which a `pub const` carries into the crates that use it, and one `include!` reads is pasted
/// wherever the macro is, so a changed file must be a module and read by no include macro. Modules a
/// macro or a function body declares, as through `cfg_if!`, are not followed, so a change to one
/// refuses.
pub fn module(root: &Path, file: &Path, sources: &[PathBuf]) -> Result<(), Refusal> {
	let (Ok(root), Ok(file)) = (fs::canonicalize(root), fs::canonicalize(file)) else {
		return Err("is gone".into());
	};
	// Most modules are declared by the file their path names, which a walk up from the file finds
	// lexing only those: lexing the whole tree, 8 MB in moq-net, takes 0.2 s.
	if !chained(&root, &file)? && !modules(&root)?.contains(&file) {
		return Err("is not a module the crate declares, so it may be read as data".into());
	}
	unembedded(&file, sources)
}

/// Follow declarations, including inline parents and #[path]. A single
/// source can define two modules, in which case one symbol is not enough.
pub fn module_path(root: &Path, file: &Path, sources: &[PathBuf]) -> Result<Vec<String>, Refusal> {
	unembedded(file, sources)?;
	if file == root {
		return Ok(Vec::new());
	}
	let compiled: BTreeSet<_> = sources.iter().collect();
	let mut pending = vec![(root.to_owned(), None::<String>, Vec::<String>::new())];
	let mut modules = BTreeMap::new();
	while let Some((path, named, scope)) = pending.pop() {
		if let Some(previous) = modules.insert(path.clone(), scope.clone()) {
			if previous != scope {
				return Err(format!("ambiguous module {}", path.display()));
			}
			continue;
		}
		// Only modules can have child declarations. Avoid tokenizing leaf
		// files (large test suites often live beside the implementation).
		let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
		if !text.contains("mod") {
			continue;
		}
		for child in children(&path, named.as_deref())? {
			let Ok(path) = fs::canonicalize(child.file) else {
				continue;
			};
			if compiled.contains(&path) {
				let mut module = scope.clone();
				module.extend(child.module);
				pending.push((path, child.named, module));
			}
		}
	}
	modules
		.remove(file)
		.ok_or_else(|| format!("no module for {}", file.display()))
}

/// A test-only source may also embed the edited module as data.
pub fn unembedded(file: &Path, sources: &[PathBuf]) -> Result<(), Refusal> {
	for source in sources {
		let Ok(text) = fs::read_to_string(source) else {
			continue;
		};
		if !text.contains("include") {
			continue;
		}
		let mut found = BTreeSet::new();
		embedded(
			lex(source, &text)?,
			source.parent().unwrap_or(Path::new("")),
			&mut found,
		)?;
		if found.contains(file) {
			return Err("is read by an include macro too".into());
		}
	}
	Ok(())
}

fn lex(file: &Path, text: &str) -> Result<TokenStream, Refusal> {
	text.parse()
		.map_err(|error| format!("its module {} does not lex: {error}", file.display()))
}

/// A file a `mod` declaration names.
struct Child {
	module: Vec<String>,
	file: PathBuf,
	/// Whether a plain `mod x;` names it rather than a `#[path]`.
	plain: bool,
	/// The module it holds when its own modules are in a directory named for it: a plain `mod x;`
	/// resolved to `x.rs` rather than `x/mod.rs`.
	named: Option<String>,
}

/// The files `module`'s `mod` declarations name, where `named` is the module it holds when its own
/// modules are in a directory named for it.
fn children(module: &Path, named: Option<&str>) -> Result<Vec<Child>, Refusal> {
	let text =
		fs::read_to_string(module).map_err(|error| format!("reading its module {}: {error}", module.display()))?;
	let dir = module.parent().unwrap_or(Path::new(""));
	let children = match named {
		Some(name) => dir.join(name),
		None => dir.to_owned(),
	};
	let mut files = Vec::new();
	declared(lex(module, &text)?, &children, dir, &mut files);
	Ok(files)
}

/// Whether the file a plain `mod` resolves `file`'s path to declares it, and is itself a module.
fn chained(root: &Path, file: &Path) -> Result<bool, Refusal> {
	if file == root {
		return Ok(true);
	}
	let Some(dir) = file.parent() else {
		return Ok(false);
	};
	let base = if file.file_name().is_some_and(|n| n == "mod.rs") {
		dir.parent()
	} else {
		Some(dir)
	};
	let Some(base) = base else {
		return Ok(false);
	};
	let mut parents = vec![base.join("mod.rs"), base.with_extension("rs")];
	if root.parent() == Some(base) {
		parents.push(root.to_owned());
	}
	for parent in parents {
		let Ok(parent) = fs::canonicalize(&parent) else {
			continue;
		};
		if parent == file || !chained(root, &parent)? {
			continue;
		}
		// A plain `mod` reached it, so its own modules are where its name puts them.
		let named = (parent != root && parent.file_name().is_some_and(|n| n != "mod.rs"))
			.then(|| parent.file_stem().map(|s| s.to_string_lossy().into_owned()))
			.flatten();
		if children(&parent, named.as_deref())?
			.iter()
			.any(|child| child.plain && fs::canonicalize(&child.file).is_ok_and(|child| child == file))
		{
			return Ok(true);
		}
	}
	Ok(false)
}

/// Every file the crate rooted at `root` compiles as a module, walking each `mod` declaration as
/// rustc resolves it.
fn modules(root: &Path) -> Result<BTreeSet<PathBuf>, Refusal> {
	let mut modules = BTreeSet::new();
	let mut files = vec![(root.to_owned(), None)];
	while let Some((file, named)) = files.pop() {
		// A declared module with no file is one a `cfg` leaves out, which rustc never reads.
		let Ok(file) = fs::canonicalize(&file) else {
			continue;
		};
		if modules.insert(file.clone()) {
			files.extend(
				children(&file, named.as_deref())?
					.into_iter()
					.map(|c| (c.file, c.named)),
			);
		}
	}
	Ok(modules)
}

/// Queue the files the `mod` declarations among a module's tokens name: `children` is where a plain
/// `mod x;` looks, and `paths` where a `#[path]` resolves. Only an inline module's braces are
/// entered, so a module a macro or a function body declares is not followed.
fn declared(tokens: TokenStream, children: &Path, paths: &Path, files: &mut Vec<Child>) {
	use syn::ext::IdentExt;
	let tokens: Vec<TokenTree> = tokens.into_iter().collect();
	// The outer attributes since the last item ended, which belong to the next.
	let mut attrs: Vec<TokenStream> = Vec::new();
	let mut at = 0;
	while let Some(token) = tokens.get(at) {
		at += 1;
		match token {
			TokenTree::Punct(hash) if hash.as_char() == '#' => match (tokens.get(at), tokens.get(at + 1)) {
				(Some(TokenTree::Group(attr)), _) if attr.delimiter() == Delimiter::Bracket => {
					attrs.push(attr.stream());
					at += 1;
				}
				// An inner attribute, which belongs to the module itself.
				(Some(TokenTree::Punct(bang)), Some(TokenTree::Group(_))) if bang.as_char() == '!' => at += 2,
				_ => {}
			},
			TokenTree::Ident(keyword) if keyword == "mod" => {
				let attrs = std::mem::take(&mut attrs);
				let (Some(TokenTree::Ident(name)), Some(body)) = (tokens.get(at), tokens.get(at + 1)) else {
					continue;
				};
				at += 2;
				// A `cfg_attr` may pick another file, which only the configuration knows.
				if attrs.iter().any(|attr| {
					let attr = attr.to_string();
					attr.starts_with("cfg_attr") && attr.contains("path")
				}) {
					continue;
				}
				let path = attrs.iter().find_map(|attr| {
					let mut attr = attr.clone().into_iter();
					match (attr.next(), attr.next()) {
						(Some(TokenTree::Ident(key)), Some(TokenTree::Punct(eq)))
							if key == "path" && eq.as_char() == '=' =>
						{
							syn::parse2::<syn::LitStr>(attr.collect()).ok().map(|path| path.value())
						}
						_ => None,
					}
				});
				let name = name.unraw().to_string();
				let first = files.len();
				match (body, path) {
					// An inline module's `#[path]` names its directory.
					(TokenTree::Group(group), Some(path)) if group.delimiter() == Delimiter::Brace => {
						declared(group.stream(), &paths.join(&path), &paths.join(&path), files);
					}
					(TokenTree::Group(group), None) if group.delimiter() == Delimiter::Brace => {
						declared(group.stream(), &children.join(&name), &children.join(&name), files);
					}
					(TokenTree::Punct(semi), Some(path)) if semi.as_char() == ';' => files.push(Child {
						module: vec![],
						file: paths.join(path),
						plain: false,
						named: None,
					}),
					(TokenTree::Punct(semi), None) if semi.as_char() == ';' => {
						let flat = children.join(format!("{name}.rs"));
						files.push(if flat.exists() {
							Child {
								module: vec![],
								file: flat,
								plain: true,
								named: Some(name.clone()),
							}
						} else {
							Child {
								module: vec![],
								file: children.join(&name).join("mod.rs"),
								plain: true,
								named: None,
							}
						});
					}
					_ => {}
				}
				for child in &mut files[first..] {
					child.module.insert(0, name.clone());
				}
			}
			// What ends an item, whose attributes the next item does not take.
			TokenTree::Punct(semi) if semi.as_char() == ';' => attrs.clear(),
			TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => attrs.clear(),
			_ => {}
		}
	}
}

/// Every file an `include!`, `include_str!`, or `include_bytes!` in `tokens` names by a literal
/// path, relative to `dir`, the directory of the file invoking it.
fn embedded(tokens: TokenStream, dir: &Path, found: &mut BTreeSet<PathBuf>) -> Result<(), Refusal> {
	use syn::ext::IdentExt;
	let tokens: Vec<TokenTree> = tokens.into_iter().collect();
	for (at, token) in tokens.iter().enumerate() {
		match token {
			TokenTree::Group(group) => embedded(group.stream(), dir, found)?,
			TokenTree::Ident(ident)
				if ["include", "include_str", "include_bytes"]
					.iter()
					.any(|m| ident.unraw() == m) =>
			{
				if let (Some(TokenTree::Punct(bang)), Some(TokenTree::Group(group))) =
					(tokens.get(at + 1), tokens.get(at + 2))
					&& bang.as_char() == '!'
				{
					let path = syn::parse2::<syn::LitStr>(group.stream())
						.map_err(|_| "a computed include macro may read it")?;
					if let Ok(path) = fs::canonicalize(dir.join(path.value())) {
						found.insert(path);
					}
				}
			}
			_ => {}
		}
	}
	Ok(())
}

fn items(old: &[Item], new: &[Item], changes: &mut Walk) -> Result<(), Refusal> {
	if old.len() != new.len() {
		return Err("added or removed an item".into());
	}
	for (old, new) in old.iter().zip(new) {
		item(old, new, changes)?;
	}
	Ok(())
}

fn item(old: &Item, new: &Item, changes: &mut Walk) -> Result<(), Refusal> {
	match (old, new) {
		(Item::Fn(old), Item::Fn(new)) => function(
			Function::new(&old.attrs, &old.vis, &old.sig, &old.block),
			Function::new(&new.attrs, &new.vis, &new.sig, &new.block),
			changes,
			true,
		),
		(Item::Impl(old), Item::Impl(new)) => {
			let header = |i: &syn::ItemImpl| {
				let mut tokens = TokenStream::new();
				for attr in &i.attrs {
					attr.to_tokens(&mut tokens);
				}
				i.modifiers.defaultness.to_tokens(&mut tokens);
				i.modifiers.polarity.to_tokens(&mut tokens);
				i.unsafety.to_tokens(&mut tokens);
				i.generics.to_tokens(&mut tokens);
				i.generics.where_clause.to_tokens(&mut tokens);
				if let Some((path, _)) = &i.trait_ {
					path.to_tokens(&mut tokens);
				}
				i.self_ty.to_tokens(&mut tokens);
				tokens
			};
			if !same_declaration(header(old), header(new)) {
				return Err(format!("changed the impl of `{}`", text(&new.self_ty)));
			}
			// Every member of a generic impl is generic.
			if let Some(why) = generic(&new.generics) {
				return placed(old, new, &format!("impl of `{}`", text(&new.self_ty)), why);
			}
			let ty = text(&new.self_ty);
			if old.items.len() != new.items.len() {
				return Err(format!("added or removed an item of the impl of `{ty}`"));
			}
			let inherent = new.trait_.is_none() && inert(&new.attrs);
			if let Changes::Coverage(edits) = &mut changes.changes {
				edits.owner = Some(ty.clone());
			}
			for (old, new) in old.items.iter().zip(&new.items) {
				match (old, new) {
					(ImplItem::Fn(old), ImplItem::Fn(new)) => function(
						Function::new(&old.attrs, &old.vis, &old.sig, &old.block),
						Function::new(&new.attrs, &new.vis, &new.sig, &new.block),
						changes,
						inherent,
					)?,
					_ => placed(
						old,
						new,
						&format!("{} in the impl of `{ty}`", member(new)),
						"may be compiled by downstream crates",
					)?,
				}
			}
			if let Changes::Coverage(edits) = &mut changes.changes {
				edits.owner = None;
			}
			Ok(())
		}
		(Item::Mod(old), Item::Mod(new)) => match (&old.content, &new.content) {
			(Some((_, old_items)), Some((_, new_items))) => {
				if !same_list(&old.attrs, &new.attrs)
					|| !same(old.vis.to_token_stream(), new.vis.to_token_stream())
					|| old.unsafety.is_some() != new.unsafety.is_some()
					|| old.ident != new.ident
				{
					return Err(format!("changed the module `{}`", new.ident));
				}
				if let Changes::Coverage(edits) = &mut changes.changes {
					edits.scope.push(old.ident.to_string());
				}
				items(old_items, new_items, changes)?;
				if let Changes::Coverage(edits) = &mut changes.changes {
					edits.scope.pop();
				}
				Ok(())
			}
			_ => unmoved(old, new, &format!("module `{}`", new.ident)),
		},
		// What only names or declares types: rustc compiles no code of it, so where it is matters
		// to no other crate.
		(Item::Use(old), Item::Use(new)) => unmoved(old, new, "`use`"),
		(Item::ExternCrate(old), Item::ExternCrate(new)) => unmoved(old, new, "`extern crate`"),
		(Item::Struct(o), Item::Struct(n))
			if matches!(changes.changes, Changes::Coverage(_))
				&& n.attrs.iter().all(|attr| {
					inert(std::slice::from_ref(attr))
						|| (attr.path().is_ident("derive")
							&& attr
								.parse_args_with(
									syn::punctuated::Punctuated::<syn::Ident, syn::Token![,]>::parse_terminated,
								)
								.is_ok_and(|traits| {
									traits.iter().all(|t| {
										matches!(
											t.to_string().as_str(),
											"Clone"
												| "Copy"
												| "Debug"
												| "Default"
												| "PartialEq"
												| "Eq"
												| "Hash"
												| "PartialOrd"
												| "Ord"
										)
									})
								}))
				}) =>
		{
			unmoved(o, n, &format!("struct `{}`", n.ident))
		}
		(Item::Struct(o), Item::Struct(n)) if inert(&n.attrs) => unmoved(o, n, &format!("struct `{}`", n.ident)),
		(Item::Enum(o), Item::Enum(n)) if inert(&n.attrs) => unmoved(o, n, &format!("enum `{}`", n.ident)),
		(Item::Union(o), Item::Union(n)) if inert(&n.attrs) => unmoved(o, n, &format!("union `{}`", n.ident)),
		(Item::Type(o), Item::Type(n)) if inert(&n.attrs) => unmoved(o, n, &format!("type `{}`", n.ident)),
		// A `macro_rules!` expands where it is invoked, whose position its spans resolve to.
		(Item::Macro(o), Item::Macro(n)) if n.ident.is_some() => {
			if same(o.to_token_stream(), n.to_token_stream()) {
				Ok(())
			} else {
				Err(format!("changed the macro `{}`", text(&n.ident)))
			}
		}
		_ if std::mem::discriminant(old) != std::mem::discriminant(new) => {
			Err("added, removed, or reordered an item".into())
		}
		_ => placed(old, new, &describe(new), "may be compiled by downstream crates"),
	}
}

/// An impl member, for messages.
fn member(item: &ImplItem) -> String {
	match item {
		ImplItem::Const(c) => format!("const `{}`", c.ident),
		ImplItem::Type(t) => format!("type `{}`", t.ident),
		ImplItem::Fn(f) => format!("function `{}`", f.sig.ident),
		_ => "item".into(),
	}
}

fn describe(item: &Item) -> String {
	let named = |kind: &str, ident: &syn::Ident| format!("{kind} `{ident}`");
	match item {
		Item::Const(i) => named("const", &i.ident),
		Item::Static(i) => named("static", &i.ident),
		Item::Trait(i) => named("trait", &i.ident),
		Item::TraitAlias(i) => named("trait alias", &i.ident),
		Item::Struct(i) => named("struct", &i.ident),
		Item::Enum(i) => named("enum", &i.ident),
		Item::Union(i) => named("union", &i.ident),
		Item::Type(i) => named("type", &i.ident),
		Item::ForeignMod(_) => "`extern` block".into(),
		Item::Macro(_) => "macro invocation".into(),
		_ => "item".into(),
	}
}

/// A function's parts, wherever it is declared.
struct Function<'a> {
	attrs: &'a [Attribute],
	vis: &'a Visibility,
	sig: &'a Signature,
	block: &'a Block,
}

impl<'a> Function<'a> {
	fn new(attrs: &'a [Attribute], vis: &'a Visibility, sig: &'a Signature, block: &'a Block) -> Self {
		Self { attrs, vis, sig, block }
	}

	fn lines(&self) -> std::ops::RangeInclusive<usize> {
		self.sig.fn_token.span.start().line..=self.block.brace_token.span.close().end().line
	}

	fn whole(&self) -> TokenStream {
		let mut tokens = self.skeleton();
		self.block.to_tokens(&mut tokens);
		tokens
	}

	/// Everything but the body.
	fn skeleton(&self) -> TokenStream {
		let mut tokens = TokenStream::new();
		for attr in self.attrs {
			attr.to_tokens(&mut tokens);
		}
		self.vis.to_tokens(&mut tokens);
		self.sig.to_tokens(&mut tokens);
		tokens
	}
}

fn function(old: Function, new: Function, changes: &mut Walk, inherent: bool) -> Result<(), Refusal> {
	let name = &new.sig.ident;
	if let Changes::Coverage(edits) = &mut changes.changes
		&& same(old.whole(), new.whole())
	{
		if flatten(old.whole(), true) != flatten(new.whole(), true) {
			// These can affect callers without leaving a guarded entry behind.
			if !same_declaration(old.skeleton(), new.skeleton())
				|| old.sig.constness.is_some()
				|| old
					.attrs
					.iter()
					.any(|a| !INERT_FN.contains(&attribute(a).as_str()) && !tool(&attribute(a)))
			{
				return Err(format!("moved a potentially copied function `{name}`"));
			}
			edits.moved.push(old.lines());
		}
		return Ok(());
	}
	if let Some(why) = shared(new.attrs, new.sig) {
		let what = format!("function `{name}`");
		return placed_tokens(old.whole(), new.whole(), &what, why);
	}
	if !same_declaration(old.skeleton(), new.skeleton()) {
		return Err(format!("changed the signature or attributes of `{name}`"));
	}
	if same(old.block.to_token_stream(), new.block.to_token_stream()) {
		// An archive recompile updates these locations. A one-function object cannot.
		if flatten(old.whole(), true) != flatten(new.whole(), true) {
			changes.changes = Changes::Archive;
		}
		return Ok(());
	}
	let mut body = Body::default();
	body.visit_block(old.block);
	body.visit_block(new.block);
	if let Some(item) = body.item {
		return Err(format!("the body of `{name}` declares {item}"));
	}
	if let Some(unknown) = body.unknown {
		return Err(format!(
			"the body of `{name}` invokes `{unknown}!`, which may expand to items"
		));
	}
	changes.invoked |= body.invoked;
	changes.bare.extend(body.bare);
	if let Changes::Coverage(edits) = &mut changes.changes {
		if !inherent
			|| body.nested
			|| body.attr
			|| new
				.attrs
				.iter()
				.any(|a| matches!(attribute(a).as_str(), "no_mangle" | "export_name"))
		{
			return Err(format!(
				"cannot resolve exported, nested or generated function `{name}`"
			));
		}
		let mut path = edits.scope.clone();
		path.extend(edits.owner.iter().cloned());
		path.push(name.to_string());
		if new.attrs.iter().any(|a| attribute(a) == "test") {
			edits.tests.insert(path[1..].join("::"));
		}
		edits.bodies.push(Definition {
			path: path.join("::"),
			lines: old.lines(),
		});
		return Ok(());
	}
	let start = name.span().start();
	if !matches!(changes.changes, Changes::None)
		|| !inherent
		|| old.sig.ident.span().start() != start
		|| body.nested
		|| body.attr
		|| uses(old.block) != uses(new.block)
		|| text(new.block).contains(crate::dedup::LIB)
	{
		changes.changes = Changes::Archive;
		return Ok(());
	}
	changes.changes = Changes::One(Target {
		line: start.line,
		column: start.column,
		name: name.to_string(),
		// A changed expansion or a nested attribute may affect the test listing,
		// or select different code under cfg(test), even inside a statement.
		shared: !body.invoked,
	});
	Ok(())
}

/// Preserve the entire call and type structure for whole-crate lints. Even
/// when every name stays put, a new receiver type can stop using a trait.
/// Erase only values in runtime expressions whose literal type stays fixed.
fn uses(block: &Block) -> Vec<Token> {
	struct Values {
		at: BTreeMap<(usize, usize), String>,
	}

	impl Visit<'_> for Values {
		fn visit_expr_lit(&mut self, expr: &syn::ExprLit) {
			let kind = match &expr.lit {
				syn::Lit::Int(n) => format!("0{}", n.suffix()),
				syn::Lit::Float(n) => format!("0.0{}", n.suffix()),
				syn::Lit::Str(_) => "\"\"".into(),
				_ => return,
			};
			let start = expr.lit.span().start();
			self.at.insert((start.line, start.column), kind);
		}

		// Const arguments and array lengths participate in method lookup.
		fn visit_generic_argument(&mut self, _: &syn::GenericArgument) {}
		fn visit_type(&mut self, _: &syn::Type) {}
		fn visit_pat(&mut self, _: &syn::Pat) {}
		fn visit_expr_const(&mut self, _: &syn::ExprConst) {}
		fn visit_expr_repeat(&mut self, expr: &syn::ExprRepeat) {
			self.visit_expr(&expr.expr);
		}

		// Macro input is opaque except for a single plain message without captures.
		fn visit_macro(&mut self, mac: &syn::Macro) {
			if let Some(name) = mac.path.segments.last().map(|s| &s.ident)
				&& matches!(name.to_string().as_str(), "eprintln" | "println" | "panic")
				&& let Ok(message) = mac.parse_body::<syn::LitStr>()
				&& !message.value().contains(['{', '}'])
			{
				let start = message.span().start();
				self.at.insert((start.line, start.column), "\"\"".into());
			}
		}
	}

	let mut values = Values { at: BTreeMap::new() };
	values.visit_block(block);
	let mut tokens = flatten(block.to_token_stream(), true);
	for token in &mut tokens {
		if let Some(value) = token.at.take().and_then(|at| values.at.remove(&at)) {
			token.text = value;
		}
	}
	tokens
}

/// Why downstream crates compile a function themselves, if they do.
fn shared(attrs: &[Attribute], sig: &Signature) -> Option<&'static str> {
	if sig.constness.is_some() {
		return Some("is a `const fn`");
	}
	if sig.asyncness.is_some() {
		return Some("is an `async fn`");
	}
	if let Some(why) = generic(&sig.generics) {
		return Some(why);
	}
	let mut opaque = Opaque(false);
	opaque.visit_signature(sig);
	if opaque.0 {
		return Some("takes or returns `impl Trait`");
	}
	for attr in attrs {
		let path = attribute(attr);
		if path == "inline" {
			let never = matches!(&attr.meta, syn::Meta::List(list) if list.tokens.to_string() == "never");
			if !never {
				return Some("is `#[inline]`");
			}
		} else if !INERT_FN.contains(&path.as_str()) && !tool(&path) {
			return Some("carries an attribute that may rewrite it");
		}
	}
	None
}

/// Attributes that leave a function's body to rustc alone.
const INERT_FN: &[&str] = &[
	"allow",
	"cfg",
	"cold",
	"deny",
	"deprecated",
	"doc",
	"expect",
	"export_name",
	"forbid",
	"ignore",
	"must_use",
	"no_mangle",
	"should_panic",
	"target_feature",
	"test",
	"track_caller",
	"warn",
];

/// Attributes that leave a type to rustc alone, generating no code from it.
const INERT_TYPE: &[&str] = &[
	"allow",
	"cfg",
	"deny",
	"deprecated",
	"doc",
	"expect",
	"forbid",
	"must_use",
	"non_exhaustive",
	"repr",
	"warn",
];

fn inert(attrs: &[Attribute]) -> bool {
	attrs.iter().all(|attr| {
		let path = attribute(attr);
		INERT_TYPE.contains(&path.as_str()) || tool(&path)
	})
}

/// A tool attribute, such as `rustfmt::skip`, which rustc ignores.
fn tool(path: &str) -> bool {
	path.starts_with("rustfmt::") || path.starts_with("clippy::")
}

/// An attribute's path, looking through `unsafe(...)`.
fn attribute(attr: &Attribute) -> String {
	let path = text(attr.path());
	if path == "unsafe"
		&& let syn::Meta::List(list) = &attr.meta
		&& let Some(TokenTree::Ident(ident)) = list.tokens.clone().into_iter().next()
	{
		return ident.to_string();
	}
	path.replace(' ', "")
}

/// Why a scope's generics make what is in it generic.
fn generic(generics: &Generics) -> Option<&'static str> {
	generics
		.params
		.iter()
		.any(|p| matches!(p, GenericParam::Type(_) | GenericParam::Const(_)))
		.then_some("is generic")
}

/// Whether a signature names `impl Trait`.
struct Opaque(bool);

impl Visit<'_> for Opaque {
	fn visit_type_impl_trait(&mut self, _: &syn::TypeImplTrait) {
		self.0 = true;
	}
}

/// With the standard prelude in scope, rustc rejects competing glob imports
/// and expansion-generated names as ambiguous (E0659). Explicit imports and
/// textual macro definitions can silently win, including in a parent file.
struct Scope<'a> {
	names: &'a BTreeSet<String>,
	ambiguous: bool,
}

impl Visit<'_> for Scope<'_> {
	fn visit_use_tree(&mut self, tree: &syn::UseTree) {
		use syn::{UseTree, ext::IdentExt};
		match tree {
			UseTree::Name(n) => self.ambiguous |= self.names.contains(&n.ident.unraw().to_string()),
			UseTree::Rename(n) => self.ambiguous |= self.names.contains(&n.rename.unraw().to_string()),
			_ => visit::visit_use_tree(self, tree),
		}
	}

	fn visit_item_macro(&mut self, item: &syn::ItemMacro) {
		use syn::ext::IdentExt;
		if let Some(name) = &item.ident {
			self.ambiguous |= self.names.contains(&name.unraw().to_string());
		}
		visit::visit_item_macro(self, item);
	}

	fn visit_attribute(&mut self, attr: &Attribute) {
		use syn::ext::IdentExt;
		if let Some(ident) = attr.path().get_ident() {
			let name = ident.unraw().to_string();
			// A cfg_attr may itself contain another cfg_attr.
			let affects = [
				"macro_use",
				"no_std",
				"no_core",
				"no_implicit_prelude",
				"prelude_import",
			];
			self.ambiguous |= affects.contains(&name.as_str())
				|| name == "cfg_attr" && affects.iter().any(|key| text(attr).contains(key));
		}
	}

	fn visit_item(&mut self, item: &Item) {
		if matches!(item, Item::Verbatim(_)) {
			self.ambiguous = true;
		}
		visit::visit_item(self, item);
	}
}

/// What a function body declares and invokes.
#[derive(Default)]
struct Body {
	nested: bool,
	attr: bool,
	/// The first item that is as visible outside the body as in it.
	item: Option<&'static str>,
	invoked: bool,
	unknown: Option<String>,
	in_item: bool,
	in_macro: bool,
	bare: BTreeSet<String>,
}

impl Visit<'_> for Body {
	fn visit_attribute(&mut self, attr: &Attribute) {
		self.attr = true;
		let path = attribute(attr);
		if self.in_item && !INERT_FN.contains(&path.as_str()) && !INERT_TYPE.contains(&path.as_str()) && !tool(&path) {
			self.item
				.get_or_insert("an item with a potentially rewriting attribute");
		}
	}

	fn visit_item(&mut self, item: &Item) {
		self.nested = true;
		if self.in_macro {
			self.item.get_or_insert("an item inside a macro");
		}
		match item {
			Item::Impl(_) => _ = self.item.get_or_insert("an `impl` block"),
			Item::Macro(m) if m.ident.is_some() => _ = self.item.get_or_insert("a macro"),
			Item::Mod(_) => _ = self.item.get_or_insert("a module"),
			_ => {}
		}
		let outer = self.in_item;
		self.in_item = true;
		visit::visit_item(self, item);
		self.in_item = outer;
	}

	fn visit_macro(&mut self, mac: &syn::Macro) {
		self.invoked = true;
		let Some(last) = mac.path.segments.last() else { return };
		let name = last.ident.to_string();
		// Even std:: can resolve to a local module. Bare names require the
		// separate crate-wide scope check. Inspect blocks and macros recursively.
		type Args = syn::punctuated::Punctuated<syn::Expr, syn::Token![,]>;
		let bare = mac.path.get_ident().is_some();
		let absolute =
			mac.path.leading_colon.is_some() && mac.path.segments.len() == 2 && mac.path.segments[0].ident == "std";
		if (bare || absolute)
			&& matches!(
				name.as_str(),
				"assert"
					| "assert_eq"
					| "assert_ne"
					| "cfg"
					| "column"
					| "concat"
					| "dbg"
					| "debug_assert"
					| "debug_assert_eq"
					| "debug_assert_ne"
					| "env"
					| "eprint"
					| "eprintln"
					| "file"
					| "format"
					| "format_args"
					| "include_bytes"
					| "include_str"
					| "line"
					| "module_path"
					| "option_env"
					| "panic"
					| "print"
					| "println"
					| "stringify"
					| "todo"
					| "unimplemented"
					| "unreachable"
					| "vec"
					| "write"
					| "writeln"
			) {
			if bare {
				self.bare.insert(name.clone());
			}
			let outer = self.in_macro;
			self.in_macro = true;
			if let Ok(args) = mac.parse_body_with(Args::parse_terminated) {
				for arg in &args {
					self.visit_expr(arg);
				}
			} else if name == "vec"
				&& let Ok(repeat) = syn::parse2::<syn::ExprRepeat>(
					TokenTree::Group(proc_macro2::Group::new(Delimiter::Bracket, mac.tokens.clone())).into(),
				) {
				self.visit_expr_repeat(&repeat);
			} else {
				self.unknown.get_or_insert(name);
			}
			self.in_macro = outer;
		} else {
			self.unknown.get_or_insert(name);
		}
	}
}

/// Compare two items with each token's position, failing if either changed.
fn placed(old: &impl ToTokens, new: &impl ToTokens, what: &str, why: &str) -> Result<(), Refusal> {
	placed_tokens(old.to_token_stream(), new.to_token_stream(), what, why)
}

fn placed_tokens(old: TokenStream, new: TokenStream, what: &str, why: &str) -> Result<(), Refusal> {
	let (old, new) = (flatten(old, true), flatten(new, true));
	if old == new {
		return Ok(());
	}
	let texts = |tokens: &[Token]| tokens.iter().map(|t| t.text.clone()).collect::<Vec<_>>();
	if texts(&old) == texts(&new) {
		Err(format!("moved the {what}, which {why}"))
	} else {
		Err(format!("edited the {what}, which {why}"))
	}
}

/// A macro in a declaration can bake its position into downstream code,
/// e.g. an enum discriminant or array length computed with line!().
fn same_declaration(old: TokenStream, new: TokenStream) -> bool {
	fn has_macro(tokens: TokenStream) -> bool {
		let mut tokens = tokens.into_iter().peekable();
		let mut ident = false;
		while let Some(token) = tokens.next() {
			match &token {
				TokenTree::Group(group) if has_macro(group.stream()) => return true,
				TokenTree::Punct(p)
					if ident && p.as_char() == '!' && matches!(tokens.peek(), Some(TokenTree::Group(_))) =>
				{
					return true;
				}
				_ => {}
			}
			ident = matches!(token, TokenTree::Ident(_));
		}
		false
	}
	let positions = has_macro(old.clone());
	flatten(old, positions) == flatten(new, positions)
}

fn unmoved(old: &impl ToTokens, new: &impl ToTokens, what: &str) -> Result<(), Refusal> {
	if same_declaration(old.to_token_stream(), new.to_token_stream()) {
		Ok(())
	} else {
		Err(format!("changed the {what}"))
	}
}

fn same(old: TokenStream, new: TokenStream) -> bool {
	flatten(old, false) == flatten(new, false)
}

fn same_list(old: &[Attribute], new: &[Attribute]) -> bool {
	let tokens = |attrs: &[Attribute]| {
		let mut tokens = TokenStream::new();
		for attr in attrs {
			attr.to_tokens(&mut tokens);
		}
		tokens
	};
	same(tokens(old), tokens(new))
}

fn text(tokens: &impl ToTokens) -> String {
	tokens.to_token_stream().to_string()
}

#[derive(Debug, PartialEq)]
struct Token {
	text: String,
	/// The line and column it starts at, when compared.
	at: Option<(usize, usize)>,
}

fn flatten(tokens: TokenStream, at: bool) -> Vec<Token> {
	let mut out = Vec::new();
	push(tokens, at, &mut out);
	out
}

fn push(tokens: TokenStream, at: bool, out: &mut Vec<Token>) {
	let position = |span: proc_macro2::Span| {
		at.then(|| {
			let start = span.start();
			(start.line, start.column)
		})
	};
	for token in tokens {
		match token {
			TokenTree::Group(group) => {
				let (open, close) = match group.delimiter() {
					Delimiter::Parenthesis => ("(", ")"),
					Delimiter::Brace => ("{", "}"),
					Delimiter::Bracket => ("[", "]"),
					Delimiter::None => ("", ""),
				};
				out.push(Token {
					text: open.into(),
					at: position(group.span_open()),
				});
				push(group.stream(), at, out);
				out.push(Token {
					text: close.into(),
					at: position(group.span_close()),
				});
			}
			TokenTree::Ident(ident) => out.push(Token {
				text: ident.to_string(),
				at: position(ident.span()),
			}),
			TokenTree::Punct(punct) => out.push(Token {
				text: format!("{}{:?}", punct.as_char(), punct.spacing()),
				at: position(punct.span()),
			}),
			TokenTree::Literal(literal) => out.push(Token {
				text: literal.to_string(),
				at: position(literal.span()),
			}),
		}
	}
}

#[cfg(test)]
mod test;
