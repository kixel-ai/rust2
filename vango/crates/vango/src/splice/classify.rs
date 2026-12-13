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
//! an expression or statements: the standard library's, a few common crates', and macros the file
//! defines that declare nothing.

use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use syn::{
	Attribute, Block, File, GenericParam, Generics, ImplItem, Item, Signature, Visibility,
	visit::{self, Visit},
};

/// Why an edit of a file is not one a splice answers.
pub type Refusal = String;

/// Compare a file's text as it was last compiled with its text now.
pub fn compare(old: &str, new: &str) -> Result<(), Refusal> {
	let old: File = syn::parse_file(old).map_err(|error| format!("its old text does not parse: {error}"))?;
	let new: File = syn::parse_file(new).map_err(|error| format!("it does not parse: {error}"))?;
	if old.shebang != new.shebang || !same_list(&old.attrs, &new.attrs) {
		return Err("changed its inner attributes".into());
	}
	let macros = Macros::of(&new.items);
	items(&old.items, &new.items, &macros)
}

fn items(old: &[Item], new: &[Item], macros: &Macros) -> Result<(), Refusal> {
	if old.len() != new.len() {
		return Err("added or removed an item".into());
	}
	for (old, new) in old.iter().zip(new) {
		item(old, new, macros)?;
	}
	Ok(())
}

fn item(old: &Item, new: &Item, macros: &Macros) -> Result<(), Refusal> {
	match (old, new) {
		(Item::Fn(old), Item::Fn(new)) => function(
			Function::new(&old.attrs, &old.vis, &old.sig, &old.block),
			Function::new(&new.attrs, &new.vis, &new.sig, &new.block),
			macros,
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
			if !same(header(old), header(new)) {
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
			for (old, new) in old.items.iter().zip(&new.items) {
				match (old, new) {
					(ImplItem::Fn(old), ImplItem::Fn(new)) => function(
						Function::new(&old.attrs, &old.vis, &old.sig, &old.block),
						Function::new(&new.attrs, &new.vis, &new.sig, &new.block),
						macros,
					)?,
					_ => placed(
						old,
						new,
						&format!("{} in the impl of `{ty}`", member(new)),
						"may be compiled by downstream crates",
					)?,
				}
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
				items(old_items, new_items, macros)
			}
			_ => unmoved(old, new, &format!("module `{}`", new.ident)),
		},
		// What only names or declares types: rustc compiles no code of it, so where it is matters
		// to no other crate.
		(Item::Use(old), Item::Use(new)) => unmoved(old, new, "`use`"),
		(Item::ExternCrate(old), Item::ExternCrate(new)) => unmoved(old, new, "`extern crate`"),
		(Item::Struct(o), Item::Struct(n)) if inert(&n.attrs) => unmoved(o, n, &format!("struct `{}`", n.ident)),
		(Item::Enum(o), Item::Enum(n)) if inert(&n.attrs) => unmoved(o, n, &format!("enum `{}`", n.ident)),
		(Item::Union(o), Item::Union(n)) if inert(&n.attrs) => unmoved(o, n, &format!("union `{}`", n.ident)),
		(Item::Type(o), Item::Type(n)) if inert(&n.attrs) => unmoved(o, n, &format!("type `{}`", n.ident)),
		// A `macro_rules!` expands where it is invoked, whose position its spans resolve to.
		(Item::Macro(o), Item::Macro(n)) if n.ident.is_some() => unmoved(o, n, &format!("macro `{}`", text(&n.ident))),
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

fn function(old: Function, new: Function, macros: &Macros) -> Result<(), Refusal> {
	let name = &new.sig.ident;
	if let Some(why) = shared(new.attrs, new.sig) {
		let what = format!("function `{name}`");
		return placed_tokens(old.whole(), new.whole(), &what, why);
	}
	if !same(old.skeleton(), new.skeleton()) {
		return Err(format!("changed the signature or attributes of `{name}`"));
	}
	if same(old.block.to_token_stream(), new.block.to_token_stream()) {
		return Ok(());
	}
	let mut body = Body::default();
	body.visit_block(new.block);
	if let Some(item) = body.item {
		return Err(format!("the body of `{name}` declares {item}"));
	}
	if let Some(unknown) = body.macros.iter().find(|m| !macros.expression(m)) {
		return Err(format!(
			"the body of `{name}` invokes `{unknown}!`, which may expand to items"
		));
	}
	Ok(())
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

/// What a function body declares and invokes.
#[derive(Default)]
struct Body {
	/// The first item that is as visible outside the body as in it.
	item: Option<&'static str>,
	macros: BTreeSet<String>,
}

impl Visit<'_> for Body {
	fn visit_item(&mut self, item: &Item) {
		match item {
			Item::Impl(_) => _ = self.item.get_or_insert("an `impl` block"),
			Item::Macro(m) if m.ident.is_some() => _ = self.item.get_or_insert("a macro"),
			Item::Mod(_) => _ = self.item.get_or_insert("a module"),
			_ => {}
		}
		visit::visit_item(self, item);
	}

	fn visit_macro(&mut self, mac: &syn::Macro) {
		if let Some(last) = mac.path.segments.last() {
			self.macros.insert(last.ident.to_string());
		}
		invoked(mac.tokens.clone(), &mut self.macros);
		visit::visit_macro(self, mac);
	}
}

/// The macros a token stream invokes, by name: every identifier followed by `!` that is not `!=`.
fn invoked(tokens: TokenStream, found: &mut BTreeSet<String>) {
	let tokens: Vec<TokenTree> = tokens.into_iter().collect();
	for (at, token) in tokens.iter().enumerate() {
		match token {
			TokenTree::Group(group) => invoked(group.stream(), found),
			TokenTree::Ident(ident) => {
				if let Some(TokenTree::Punct(bang)) = tokens.get(at + 1)
					&& bang.as_char() == '!'
					&& !matches!(tokens.get(at + 2), Some(TokenTree::Punct(p)) if p.as_char() == '=' && bang.spacing() == proc_macro2::Spacing::Joint)
				{
					found.insert(ident.to_string());
				}
			}
			_ => {}
		}
	}
}

/// Macros known to expand to an expression or statements and nothing visible outside them.
const EXPRESSION_MACROS: &[&str] = &[
	// std, core, and alloc.
	"addr_of",
	"addr_of_mut",
	"assert",
	"assert_eq",
	"assert_matches",
	"assert_ne",
	"cfg",
	"column",
	"compile_error",
	"concat",
	"dbg",
	"debug_assert",
	"debug_assert_eq",
	"debug_assert_matches",
	"debug_assert_ne",
	"env",
	"eprint",
	"eprintln",
	"file",
	"format",
	"format_args",
	"include_bytes",
	"include_str",
	"line",
	"matches",
	"module_path",
	"offset_of",
	"option_env",
	"panic",
	"pin",
	"print",
	"println",
	"ready",
	"stringify",
	"todo",
	"unimplemented",
	"unreachable",
	"vec",
	"write",
	"writeln",
	// anyhow.
	"anyhow",
	"bail",
	"ensure",
	"format_err",
	// log and tracing.
	"debug",
	"debug_span",
	"enabled",
	"error",
	"error_span",
	"event",
	"info",
	"info_span",
	"log",
	"log_enabled",
	"span",
	"trace",
	"trace_span",
	"warn",
	"warn_span",
	// tokio, futures, and serde_json.
	"join",
	"json",
	"pin_mut",
	"select",
	"select_biased",
	"try_join",
];

/// The `macro_rules!` a file defines, and which of them expand only to expressions or statements.
struct Macros {
	/// Defined here, so a name the file shadows is judged by its own definition.
	local: BTreeSet<String>,
	safe: BTreeSet<String>,
}

impl Macros {
	fn of(items: &[Item]) -> Self {
		let mut defined: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
		let mut unsafe_: BTreeSet<String> = BTreeSet::new();
		collect(items, &mut defined, &mut unsafe_);
		let local: BTreeSet<String> = defined.keys().cloned().collect();
		let mut safe: BTreeSet<String> = local.difference(&unsafe_).cloned().collect();
		// Drop macros that invoke one neither known nor safe until none does.
		loop {
			let before = safe.len();
			let allowed = |name: &String, safe: &BTreeSet<String>| {
				safe.contains(name) || (!local.contains(name) && EXPRESSION_MACROS.contains(&name.as_str()))
			};
			safe = safe
				.iter()
				.filter(|name| defined[*name].iter().all(|called| allowed(called, &safe)))
				.cloned()
				.collect();
			if safe.len() == before {
				break;
			}
		}
		Self { local, safe }
	}

	fn expression(&self, name: &str) -> bool {
		if self.local.contains(name) {
			self.safe.contains(name)
		} else {
			EXPRESSION_MACROS.contains(&name)
		}
	}
}

/// Every `macro_rules!` among `items`, with the macros its rules invoke, marking those whose rules
/// may declare an item that is visible outside the body expanding it.
fn collect(items: &[Item], defined: &mut BTreeMap<String, BTreeSet<String>>, unsafe_: &mut BTreeSet<String>) {
	for item in items {
		match item {
			Item::Macro(m) if m.ident.is_some() => {
				let name = text(&m.ident);
				let mut called = BTreeSet::new();
				invoked(m.mac.tokens.clone(), &mut called);
				if declares(m.mac.tokens.clone()) || defined.contains_key(&name) {
					unsafe_.insert(name.clone());
				}
				defined.entry(name).or_default().extend(called);
			}
			Item::Mod(m) => {
				if let Some((_, items)) = &m.content {
					collect(items, defined, unsafe_);
				}
			}
			_ => {}
		}
	}
}

/// Whether tokens may declare an `impl`, a module, or a macro.
fn declares(tokens: TokenStream) -> bool {
	tokens.into_iter().any(|token| match token {
		TokenTree::Ident(ident) => ident == "impl" || ident == "mod" || ident == "macro_rules",
		TokenTree::Group(group) => declares(group.stream()),
		_ => false,
	})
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

/// Compare two items' tokens, wherever they are.
fn unmoved(old: &impl ToTokens, new: &impl ToTokens, what: &str) -> Result<(), Refusal> {
	if same(old.to_token_stream(), new.to_token_stream()) {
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
