//! `test` mode: compile a library's unit tests as an overlay crate over its rlib.
//!
//! The overlay is the library's own source with `--test`, cut down before expansion. It keeps
//! every module, every test item (`#[cfg(test)]` or `#[test]`), and each glob import, `as _`
//! import, `extern crate`, and `macro_rules!`, which test code may name and which define no
//! code of their own. Every other name a module binds, by an item or an import, becomes one
//! `use` of the library module's binding of that name, with the binding's own visibility, so a
//! path names the same items in the same module as in the library, in every namespace, and
//! shadows a glob import as the definition did. A name a module shares with one of its own
//! modules comes instead from a glob of the library's module, which that module shadows.
//! [`crate::privacy`] then lets the overlay see the library's private items exactly where the
//! library's own modules could.
//!
//! What the overlay leaves out compiles once, in the library: its code runs from the rlib,
//! its statics have one address, and its types are the library's own.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rustc_ast::token::{Delimiter, TokenKind};
use rustc_ast::tokenstream::{TokenStream, TokenTree};
use rustc_ast::visit::{self, Visitor};
use rustc_ast::{self as ast, Inline, ItemKind, ModKind, UseTreeKind};
use rustc_driver::Compilation;
use rustc_expand::module::{DirOwnership, default_submod_path};
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;
use rustc_parse::exp;
use rustc_parse::lexer::StripTokens;
use rustc_parse::parser::{AllowConstBlockItems, ForceCollect};
use rustc_session::Session;
use rustc_session::config::Cfg;
use rustc_span::edition::Edition;
use rustc_span::{FileName, Ident, kw, sym};
use thin_vec::ThinVec;

use crate::{LIB, REFUSED, cfg, expansion, library, listing, privacy};

/// Compile the overlay, then expand the original crate's test build when the overlay dropped
/// code whose expansion could have defined tests, or when the library's expansion could depend
/// on `cfg(test)`: the overlay must list the same tests, and library code expand as the `lib`
/// compile's did.
pub fn run(args: &[String]) -> ExitCode {
	let file = match baseline::<Vec<expansion::Item>>(args) {
		Ok(file) => file,
		Err(reason) => return refuse(&reason),
	};
	// Vango places its libtest facade immediately after --test. It is absent from
	// the library's prelude. Keep checking a real dependency also named test.
	let adapter = args.windows(3).any(|window| {
		window[0] == "--test"
			&& window[1] == "--extern"
			&& window[2]
				.strip_prefix("test=")
				.and_then(|path| Path::new(path).file_name())
				.is_some_and(|name| name.as_encoded_bytes().starts_with(b"libvango_adapter-"))
	}) && externs(args)
		.filter(|arg| *arg == "test" || arg.starts_with("test="))
		.count()
		== 1;
	let mut overlay = Callbacks {
		adapter,
		..Default::default()
	};
	let status = rust2_driver::rustc::session(args, &mut overlay);
	if let Some(reason) = overlay.refusal {
		return refuse(&reason);
	}
	if status != ExitCode::SUCCESS {
		return status;
	}
	if overlay.check_listing || file.expansion.is_some() {
		let original: Vec<String> = without_lib(args);
		let mut listing = listing::Original {
			expected: file.expansion.map(|items| (items, overlay.test_ranges)),
			..Default::default()
		};
		let status = rust2_driver::rustc::session(&original, &mut listing);
		if status != ExitCode::SUCCESS {
			return refuse("expanding the crate's own test build failed");
		}
		let (Some(tests), Some(overlay_tests)) = (listing.tests, overlay.tests) else {
			unreachable!("both compiles expanded");
		};
		if tests != overlay_tests {
			let missing: Vec<_> = tests.difference(&overlay_tests).collect();
			return refuse(&format!("the overlay lacks tests the crate defines: {missing:?}"));
		}
		if let Some(item) = listing.differs {
			return refuse(&format!("{item} expands differently under `cfg(test)`"));
		}
	}
	ExitCode::SUCCESS
}

pub fn baseline<E: serde::de::DeserializeOwned>(args: &[String]) -> Result<library::File<E>, String> {
	let rlib = lib_path(args).ok_or("missing library")?;
	let path = library::File::beside(&rlib).ok_or("expected an rlib")?;
	let bytes = std::fs::read(path).map_err(|e| format!("reading the library file: {e}"))?;
	let mut file: library::File<E> =
		serde_json::from_slice(&bytes).map_err(|e| format!("parsing the library file: {e}"))?;
	privacy::init(rlib, crate::adt::Adts::new(std::mem::take(&mut file.adts)));
	Ok(file)
}

pub fn refuse(reason: &str) -> ExitCode {
	eprintln!("vango-driver: refused: {reason}");
	ExitCode::from(REFUSED)
}

/// The rlib `--extern __vango_lib=<rlib>` names.
fn lib_path(args: &[String]) -> Option<PathBuf> {
	let prefix = format!("{LIB}=");
	externs(args).find_map(|value| value.strip_prefix(&prefix).map(PathBuf::from))
}

fn externs(args: &[String]) -> impl Iterator<Item = &str> {
	args.iter().enumerate().filter_map(|(i, arg)| {
		if arg == "--extern" {
			args.get(i + 1).map(String::as_str)
		} else {
			arg.strip_prefix("--extern=")
		}
	})
}

/// The arguments without the library's `--extern`, for the original crate's listing.
fn without_lib(args: &[String]) -> Vec<String> {
	let prefix = format!("{LIB}=");
	let mut out = Vec::with_capacity(args.len());
	let mut skip = false;
	for (i, arg) in args.iter().enumerate() {
		if skip {
			skip = false;
			continue;
		}
		if arg == "--extern" && args.get(i + 1).is_some_and(|v| v.starts_with(&prefix)) {
			skip = true;
			continue;
		}
		if arg.strip_prefix("--extern=").is_some_and(|v| v.starts_with(&prefix)) {
			continue;
		}
		out.push(arg.clone());
	}
	out
}

#[derive(Default)]
struct Callbacks {
	adapter: bool,
	refusal: Option<String>,
	/// The overlay dropped code whose expansion could define tests of its own.
	check_listing: bool,
	tests: Option<std::collections::BTreeSet<String>>,
	/// The source of each test item the overlay kept.
	test_ranges: Vec<expansion::Range>,
}

impl rustc_driver::Callbacks for Callbacks {
	fn config(&mut self, config: &mut Config) {
		crate::library::separate_incremental(config, "test");
		config.override_queries = Some(privacy::provide);
	}

	fn after_crate_root_parsing(&mut self, compiler: &Compiler, krate: &mut ast::Crate) -> Compilation {
		let sess = &compiler.sess;
		if sess.edition() == Edition::Edition2015 {
			self.refusal = Some("edition 2015, whose `::` paths do not name extern crates".to_owned());
			return Compilation::Stop;
		}
		let mut cut = Cut::new(sess);
		if self.adapter {
			cut.externs.remove(&sym::test);
		}
		match cut.krate(krate, None) {
			Ok(()) => {
				self.check_listing = cut.check_listing;
				self.test_ranges = cut.test_ranges;
				Compilation::Continue
			}
			Err(reason) => {
				self.refusal = Some(reason);
				Compilation::Stop
			}
		}
	}

	fn after_expansion<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		if let Err(reason) = privacy::intern(tcx) {
			self.refusal = Some(reason);
			return Compilation::Stop;
		}
		self.tests = Some(listing::collect(tcx));
		Compilation::Continue
	}
}

/// The cut from the library's source to the overlay's.
pub struct Cut<'a> {
	sess: &'a Session,
	cfg: &'a Cfg,
	check_listing: bool,
	snippets: usize,
	/// Names test items bind in library modules, each with its module.
	test_names: Vec<(Ident, String)>,
	/// `macro_rules!` names test items define in library modules, each with its module.
	test_macros: Vec<(Ident, String)>,
	/// The source of each test item.
	test_ranges: Vec<expansion::Range>,
	/// Every macro library code calls, and every identifier in its macros' tokens.
	lib_macros: std::collections::HashSet<rustc_span::Symbol>,
	/// The crates the extern prelude names, which a test item would shadow.
	externs: std::collections::HashSet<rustc_span::Symbol>,
}

type Refusal = String;

impl<'a> Cut<'a> {
	pub fn new(sess: &'a Session) -> Self {
		Self {
			sess,
			cfg: &sess.config,
			check_listing: false,
			snippets: 0,
			test_names: Vec::new(),
			test_macros: Vec::new(),
			test_ranges: Vec::new(),
			lib_macros: Default::default(),
			externs: (sess.opts.externs.iter().map(|(name, _)| name.as_str()))
				.chain(["std", "core"])
				.map(rustc_span::Symbol::intern)
				.collect(),
		}
	}

	pub fn krate(&mut self, krate: &mut ast::Crate, target: Option<&crate::splice::Function>) -> Result<(), Refusal> {
		if target.is_none() {
			for attr in &krate.attrs {
				check_attr(self.cfg, attr)?;
			}
		} else if self.sess.edition() == Edition::Edition2015 {
			return Err("edition 2015".into());
		}
		let root = match self.sess.source_map().span_to_filename(krate.spans.inner_span) {
			FileName::Real(real) => real
				.local_path()
				.map(Path::to_owned)
				.ok_or("a crate root with no local path")?,
			_ => return Err("a crate root that is not a file".to_owned()),
		};
		let dir = root.parent().map(Path::to_owned).unwrap_or_default();
		self.module(
			&mut krate.items,
			&[],
			&dir,
			DirOwnership::Owned { relative: None },
			target,
		)?;
		if target.is_some() {
			// Even a lone free function with no imports needs its library loaded before
			// we resolve the original DefPathHash.
			krate.items.extend(self.parse(format!("extern crate {LIB} as _;"))?);
			return Ok(());
		}
		// In the test build, a test item shadows what library code would find through a prelude,
		// and a test-only `macro_rules!` the macros library code calls after it, unlike in the
		// library the overlay links. Every other name it shares with library code is a local, which
		// shadows it, or a conflict both builds report.
		let prelude = |ident: &Ident| PRELUDE.contains(&ident.as_str()) || self.externs.contains(&ident.name);
		let shadowing: Vec<String> = (self.test_names.iter().filter(|(ident, _)| prelude(ident)))
			.chain(
				self.test_macros
					.iter()
					.filter(|(ident, _)| self.lib_macros.contains(&ident.name)),
			)
			.map(|(ident, module)| format!("{module}::{ident}"))
			.collect();
		if !shadowing.is_empty() {
			return Err(format!(
				"test items {shadowing:?} could shadow what library code names through a prelude"
			));
		}
		Ok(())
	}

	/// Record the names a test item in a library module binds.
	fn test_item(&mut self, item: &ast::Item, path: &[Ident]) -> Result<(), Refusal> {
		self.test_ranges.push(expansion::Range::of(self.sess, item));
		let module = module_name(path);
		match &item.kind {
			ItemKind::Use(tree) if !has_glob(tree) => {
				let mut named = Vec::new();
				bindings(tree, &[], &mut named, &mut Vec::new(), &item.vis);
				(self.test_names).extend(named.into_iter().map(|(ident, _)| (ident, module.clone())));
			}
			ItemKind::Use(_) | ItemKind::MacCall(_) | ItemKind::DelegationMac(_) => {
				return Err(format!(
					"`{module}` has a test-only glob import or macro call, whose names could shadow what library code names"
				));
			}
			ItemKind::MacroDef(ident, _) => self.test_macros.push((*ident, module)),
			kind => self.test_names.extend(kind.ident().map(|ident| (ident, module))),
		}
		Ok(())
	}

	fn module(
		&mut self,
		items: &mut ThinVec<Box<ast::Item>>,
		path: &[Ident],
		dir: &Path,
		ownership: DirOwnership,
		target: Option<&crate::splice::Function>,
	) -> Result<(), Refusal> {
		let mut imports: Vec<(Ident, ast::Visibility)> = Vec::new();
		// Items written out in full, with the visibility to give each.
		let mut generated: Vec<(String, Option<ast::Visibility>)> = Vec::new();
		let mut glob = false;
		// The modules the overlay mirrors, whose names an explicit import would bind twice.
		let mut modules = std::collections::HashSet::new();
		let mut test_binding = false;
		let mut dropped_expansion = false;
		for mut item in std::mem::take(items) {
			let mut value = cfg::of_item(self.cfg, &item.attrs)?;
			if let Some(target) = target {
				if !value.lib || is_test(&item.attrs) {
					continue;
				}
				if let ItemKind::Mod(_, ident, _) = item.kind
					&& !target.module.get(path.len()).is_some_and(|name| name == ident.as_str())
				{
					if item.attrs.iter().any(|a| a.has_name(sym::macro_use)) {
						return Err("a sibling module exports macros".into());
					}
					imports.push((ident, item.vis.clone()));
					continue;
				}
				if target.keep(self.sess, &mut item, path.len()) {
					// Its callers live in the baseline, out of sight of this crate's lints.
					self.allow(&mut item, "dead_code");
					items.push(item);
					continue;
				}
			}
			if let ItemKind::Mod(_, ident, ModKind::Unloaded) = item.kind
				&& value.lib
			{
				// A file's own `#![cfg(..)]` gates its module too, so load it before judging.
				self.load(&mut item, ident, dir, ownership)?;
				value = cfg::of_item(self.cfg, &item.attrs)?;
			}
			if target.is_some() {
				if !value.lib {
					continue;
				}
			} else {
				match (value.lib, value.test) {
					(false, false) => continue,
					(true, false) => {
						return Err(format!("`{}` exists only outside `cfg(test)`", describe(&item, path)));
					}
					(false, true) => {
						test_binding |= !matches!(item.kind, ItemKind::Mod(..));
						self.test_item(&item, path)?;
						items.push(item);
						continue;
					}
					(true, true) => {}
				}
				if is_test(&item.attrs) {
					test_binding = true;
					self.test_item(&item, path)?;
					items.push(item);
					continue;
				}
				for attr in &item.attrs {
					check_attr(self.cfg, attr)?;
				}
			}
			for attr in &item.attrs {
				dropped_expansion |= !inert(attr);
			}
			if let ItemKind::Mod(_, ident, ModKind::Loaded(_, inline, _)) = &item.kind {
				let ident = *ident;
				let (child_dir, child_ownership) = match inline {
					Inline::Yes => inline_dir(&item.attrs, ident, dir, ownership),
					Inline::No { .. } => self.loaded_dir(&item.attrs, ident, dir, ownership)?,
				};
				let ItemKind::Mod(_, _, ModKind::Loaded(children, ..)) = &mut item.kind else {
					unreachable!("matched above")
				};
				modules.insert(ident.name);
				let mut child_path = path.to_vec();
				child_path.push(ident);
				self.module(children, &child_path, &child_dir, child_ownership, target)?;
				items.push(item);
				continue;
			}
			if target.is_none() {
				scan(self.cfg, &item, &mut self.lib_macros)?;
			}
			match &item.kind {
				ItemKind::Mod(..) => unreachable!("loaded above"),
				ItemKind::MacroDef(..) => {
					self.allow(&mut item, "unused_macros, unused_macro_rules");
					items.push(item);
				}
				ItemKind::Use(tree) => {
					// Each name it binds becomes an import of the library module's binding, so one
					// `use` per name brings every namespace the module binds it in. What binds no
					// name, a glob or an `as _`, stays as written.
					let mut unnamed = Vec::new();
					bindings(tree, &[], &mut imports, &mut unnamed, &item.vis);
					glob |= has_glob(tree);
					for (source, vis) in unnamed {
						generated.push((source, Some(vis)));
					}
				}
				ItemKind::ExternCrate(_, ident) => {
					self.externs.insert(ident.name);
					self.allow(&mut item, "unused_extern_crates");
					items.push(item);
				}
				ItemKind::MacCall(_) | ItemKind::DelegationMac(_) => dropped_expansion = true,
				ItemKind::ForeignMod(foreign) => {
					for foreign_item in &foreign.items {
						if !cfg::of_item(self.cfg, &foreign_item.attrs)?.lib {
							continue;
						}
						if let Some(ident) = foreign_item.kind.ident() {
							imports.push((ident, foreign_item.vis.clone()));
						} else {
							dropped_expansion = true;
						}
					}
				}
				kind => {
					if let Some(ident) = kind.ident()
						&& ident.name != kw::Underscore
					{
						imports.push((ident, item.vis.clone()));
					}
				}
			}
		}
		if glob && test_binding {
			return Err(format!(
				"`{}` declares a test item beside a glob import, which it could shadow in library code",
				module_name(path)
			));
		}
		let mut seen = std::collections::HashSet::new();
		// A name a mirrored module binds, the glob below brings in its other namespaces.
		let mut beside_module = false;
		for (ident, vis) in imports {
			if modules.contains(&ident.name) {
				beside_module = true;
			} else if seen.insert(ident.name) {
				let source = format!(
					"#[allow(unused_imports, deprecated)] use ::{LIB}{}::{ident};\n",
					segments(path)
				);
				generated.push((source, Some(vis)));
			}
		}
		if dropped_expansion || beside_module {
			// Items a dropped macro defined have no name here: a glob finds them, below
			// every definition and import, and the listing check finds any tests they were.
			self.check_listing |= dropped_expansion;
			generated.push((
				format!("#[allow(unused_imports)] use ::{LIB}{}::*;\n", segments(path)),
				None,
			));
		}
		if !generated.is_empty() {
			let (source, visibilities): (String, Vec<_>) = generated.into_iter().unzip();
			for (mut item, vis) in self.parse(source)?.into_iter().zip(visibilities) {
				if let Some(vis) = vis {
					item.vis = vis;
				}
				items.push(item);
			}
		}
		Ok(())
	}

	/// Load an out-of-line module as expansion would, adding the file's inner attributes.
	fn load(&mut self, item: &mut ast::Item, ident: Ident, dir: &Path, ownership: DirOwnership) -> Result<(), Refusal> {
		if item.attrs.iter().any(|a| a.has_name(sym::cfg_attr)) {
			return Err(format!(
				"`mod {ident};` carries a `cfg_attr`, which could move its file"
			));
		}
		let (file, _) = self.file(&item.attrs, ident, dir, ownership)?;
		let mut parser = rustc_parse::new_parser_from_file(
			&self.sess.psess,
			&file,
			StripTokens::ShebangAndFrontmatter,
			Some(item.span),
		)
		.map_err(|diags| {
			diags.into_iter().for_each(|d| d.cancel());
			format!("parsing {}", file.display())
		})?;
		let (inner, children, spans) = parser.parse_mod(exp!(Eof)).map_err(|diag| {
			diag.cancel();
			format!("parsing {}", file.display())
		})?;
		item.attrs.extend(inner);
		let ItemKind::Mod(_, _, kind) = &mut item.kind else {
			unreachable!("a module")
		};
		*kind = ModKind::Loaded(
			children,
			Inline::No {
				had_parse_error: Ok(()),
			},
			spans,
		);
		Ok(())
	}

	/// The file of `mod ident;` and the ownership its own children inherit.
	fn file(
		&self,
		attrs: &[ast::Attribute],
		ident: Ident,
		dir: &Path,
		ownership: DirOwnership,
	) -> Result<(PathBuf, DirOwnership), Refusal> {
		if let Some(path) = path_attr(attrs)? {
			return Ok((dir.join(path), DirOwnership::Owned { relative: None }));
		}
		let DirOwnership::Owned { relative } = ownership else {
			return Err(format!("`mod {ident};` in a block"));
		};
		let found = default_submod_path(&self.sess.psess, ident, relative, dir).map_err(|error| {
			let _ = error;
			format!("finding the file of `mod {ident};`")
		})?;
		Ok((found.file_path, found.dir_ownership))
	}

	fn loaded_dir(
		&self,
		attrs: &[ast::Attribute],
		ident: Ident,
		dir: &Path,
		ownership: DirOwnership,
	) -> Result<(PathBuf, DirOwnership), Refusal> {
		let (file, ownership) = self.file(attrs, ident, dir, ownership)?;
		Ok((file.parent().map(Path::to_owned).unwrap_or(file), ownership))
	}

	fn allow(&mut self, item: &mut ast::Item, lints: &str) {
		let attrs = self
			.parse(format!("#[allow({lints})] fn f() {{}}"))
			.expect("a valid attribute")
			.pop()
			.expect("one item")
			.attrs;
		item.attrs.extend(attrs);
	}

	fn parse(&mut self, source: String) -> Result<ThinVec<Box<ast::Item>>, Refusal> {
		self.snippets += 1;
		let name = FileName::Custom(format!("vango overlay {}", self.snippets));
		let mut parser =
			rustc_parse::new_parser_from_source_str(&self.sess.psess, name, source.clone(), StripTokens::Nothing)
				.map_err(|diags| {
					diags.into_iter().for_each(|d| d.cancel());
					format!("parsing generated items: {source}")
				})?;
		let mut items = ThinVec::new();
		loop {
			match parser.parse_item(ForceCollect::No, AllowConstBlockItems::No) {
				Ok(Some(item)) => items.push(item),
				Ok(None) => return Ok(items),
				Err(diag) => {
					diag.cancel();
					return Err(format!("parsing generated items: {source}"));
				}
			}
		}
	}
}

/// The directory an inline `mod ident { .. }`'s children resolve against, as rustc_expand finds it.
fn inline_dir(attrs: &[ast::Attribute], ident: Ident, dir: &Path, ownership: DirOwnership) -> (PathBuf, DirOwnership) {
	if let Ok(Some(path)) = path_attr(attrs) {
		// An inline module's `#[path]` names its directory.
		return (dir.join(path), DirOwnership::Owned { relative: None });
	}
	let mut dir = dir.to_owned();
	let mut ownership = ownership;
	if let DirOwnership::Owned { relative } = &mut ownership
		&& let Some(relative) = relative.take()
	{
		dir.push(relative.as_str());
	}
	dir.push(ident.as_str());
	(dir, ownership)
}

fn path_attr(attrs: &[ast::Attribute]) -> Result<Option<String>, Refusal> {
	let Some(attr) = attrs.iter().find(|a| a.has_name(sym::path)) else {
		return Ok(None);
	};
	let value = attr.value_str().ok_or("a `#[path]` without a literal")?;
	Ok(Some(value.to_string()))
}

fn segments(path: &[Ident]) -> String {
	path.iter().map(|ident| format!("::{ident}")).collect()
}

fn module_name(path: &[Ident]) -> String {
	if path.is_empty() {
		"crate".to_owned()
	} else {
		format!("crate{}", segments(path))
	}
}

fn describe(item: &ast::Item, path: &[Ident]) -> String {
	match item.kind.ident() {
		Some(ident) => format!("{}::{ident}", module_name(path)),
		None => format!("an item of `{}`", module_name(path)),
	}
}

/// Each name `tree` binds, as an import of the library's, and each of its leaves that binds no
/// name, written out as a `use` of its own.
fn bindings(
	tree: &ast::UseTree,
	outer: &[String],
	named: &mut Vec<(Ident, ast::Visibility)>,
	unnamed: &mut Vec<(String, ast::Visibility)>,
	vis: &ast::Visibility,
) {
	let mut prefix = outer.to_vec();
	prefix.extend(tree.prefix.segments.iter().map(|segment| match segment.ident.name {
		// `use ::a` prints as `::a` once joined.
		kw::PathRoot => String::new(),
		_ => rustc_ast_pretty::pprust::path_segment_to_string(segment),
	}));
	let path = || prefix.join("::");
	match &tree.kind {
		UseTreeKind::Simple(Some(rename)) if rename.name == kw::Underscore => {
			unnamed.push((
				format!("#[allow(unused_imports, deprecated)] use {} as _;\n", path()),
				vis.clone(),
			));
		}
		UseTreeKind::Simple(rename) => {
			let last = tree.prefix.segments.last().map(|segment| segment.ident);
			let ident = match (rename, last) {
				(Some(rename), _) => *rename,
				// `use a::{self}` binds `a`.
				(None, Some(last)) if last.name == kw::SelfLower => match outer.last() {
					Some(name) => Ident::from_str_and_span(name, last.span),
					None => return,
				},
				(None, Some(last)) => last,
				(None, None) => return,
			};
			named.push((ident, vis.clone()));
		}
		UseTreeKind::Glob(_) => {
			unnamed.push((format!("#[allow(unused_imports)] use {}::*;\n", path()), vis.clone()));
		}
		UseTreeKind::Nested { items, .. } => {
			for nested in items {
				bindings(&nested.inner, &prefix, named, unnamed, vis);
			}
		}
	}
}

fn has_glob(tree: &ast::UseTree) -> bool {
	match &tree.kind {
		UseTreeKind::Glob(_) => true,
		UseTreeKind::Nested { items, .. } => items.iter().any(|nested| has_glob(&nested.inner)),
		UseTreeKind::Simple(_) => false,
	}
}

/// Whether an item is a test function: `#[test]`, `#[bench]`, or an attribute macro named
/// `test`, such as `#[tokio::test]`, which compile only into the test build.
fn is_test(attrs: &[ast::Attribute]) -> bool {
	attrs.iter().any(|attr| {
		attr.has_name(sym::test)
			|| attr.has_name(sym::bench)
			|| attr.path().last().is_some_and(|name| *name == sym::test)
	})
}

/// The std prelude's names in every edition, and the primitive types.
const PRELUDE: &[&str] = &[
	"AsMut",
	"AsRef",
	"AsyncFn",
	"AsyncFnMut",
	"AsyncFnOnce",
	"Box",
	"Clone",
	"Copy",
	"Default",
	"DoubleEndedIterator",
	"Drop",
	"Eq",
	"Err",
	"ExactSizeIterator",
	"Extend",
	"Fn",
	"FnMut",
	"FnOnce",
	"From",
	"FromIterator",
	"Future",
	"Into",
	"IntoFuture",
	"IntoIterator",
	"Iterator",
	"None",
	"Ok",
	"Option",
	"Ord",
	"PartialEq",
	"PartialOrd",
	"Result",
	"Send",
	"Sized",
	"Some",
	"String",
	"Sync",
	"ToOwned",
	"ToString",
	"TryFrom",
	"TryInto",
	"Unpin",
	"Vec",
	"align_of",
	"align_of_val",
	"drop",
	"size_of",
	"size_of_val",
	"bool",
	"char",
	"f16",
	"f32",
	"f64",
	"f128",
	"i8",
	"i16",
	"i32",
	"i64",
	"i128",
	"isize",
	"str",
	"u8",
	"u16",
	"u32",
	"u64",
	"u128",
	"usize",
];

/// Whether an attribute is no macro, or one that cannot expand an item into test items.
fn inert(attr: &ast::Attribute) -> bool {
	let ast::AttrKind::Normal(normal) = &attr.kind else {
		// A doc comment.
		return true;
	};
	let path: Vec<String> = attr.path().iter().map(|name| name.to_string()).collect();
	inert_path(&path, &normal.item.args.inner_tokens())
}

/// Whether the attribute `path` with argument tokens `args` is inert.
fn inert_path(path: &[String], args: &TokenStream) -> bool {
	const INERT: &[&str] = &[
		"allow",
		"automatically_derived",
		"cfg",
		"cold",
		"coverage",
		"deny",
		"deprecated",
		"diagnostic",
		"doc",
		"expect",
		"export_name",
		"forbid",
		"global_allocator",
		"inline",
		"instruction_set",
		"link",
		"link_name",
		"link_section",
		"macro_export",
		"macro_use",
		"must_use",
		"no_mangle",
		"non_exhaustive",
		"optimize",
		"path",
		"repr",
		"target_feature",
		"track_caller",
		"used",
		"warn",
	];
	// The derives std defines, which expand to one impl each.
	const STD_DERIVES: &[&str] = &[
		"Clone",
		"Copy",
		"Debug",
		"Default",
		"Eq",
		"Hash",
		"Ord",
		"PartialEq",
		"PartialOrd",
	];
	match path {
		[name] if name == "derive" => chunks(args).all(|chunk| match &attr_path(&chunk).0[..] {
			[name] | [_, _, name] => STD_DERIVES.contains(&name.as_str()),
			_ => false,
		}),
		// Inert when every attribute it applies is.
		[name] if name == "cfg_attr" => chunks(args).skip(1).all(|chunk| {
			let (path, args) = attr_path(&chunk);
			inert_path(&path, &args)
		}),
		[name] => INERT.contains(&name.as_str()),
		[tool, ..] => matches!(tool.as_str(), "rustfmt" | "clippy" | "diagnostic" | "rustc"),
		[] => false,
	}
}

/// `tokens` split at its top-level commas.
fn chunks(tokens: &TokenStream) -> impl Iterator<Item = Vec<TokenTree>> {
	let mut chunks = vec![Vec::new()];
	for tree in tokens.iter() {
		match tree {
			TokenTree::Token(token, _) if token.kind == TokenKind::Comma => chunks.push(Vec::new()),
			tree => chunks.last_mut().expect("one chunk").push(tree.clone()),
		}
	}
	chunks.into_iter().filter(|chunk| !chunk.is_empty())
}

/// An attribute's path, without a leading `::`, and its delimited arguments' tokens.
fn attr_path(tokens: &[TokenTree]) -> (Vec<String>, TokenStream) {
	let mut path = Vec::new();
	let mut args = TokenStream::default();
	for tree in tokens {
		match tree {
			TokenTree::Token(token, _) => {
				if let Some((ident, _)) = token.ident() {
					path.push(ident.to_string());
				}
			}
			TokenTree::Delimited(_, _, _, inner) => {
				args = inner.clone();
				break;
			}
		}
	}
	(path, args)
}

/// Refuse an attribute that makes library code depend on `test`.
fn check_attr(cfg: &Cfg, attr: &ast::Attribute) -> Result<(), Refusal> {
	let ast::AttrKind::Normal(normal) = &attr.kind else {
		return Ok(());
	};
	let tokens = normal.item.args.inner_tokens();
	// A `cfg_attr` whose predicate holds in both builds can still apply a `cfg` naming `test`.
	let depends = cfg_test_in(&tokens)
		|| cfg::predicate(attr).is_some_and(|pred| match cfg::eval(cfg, &pred) {
			Ok(value) => value.lib != value.test,
			Err(_) => mentions_test(&tokens),
		});
	if depends {
		return Err(format!("`{}` in library code", attr_text(attr)));
	}
	Ok(())
}

fn attr_text(attr: &ast::Attribute) -> String {
	rustc_ast_pretty::pprust::attribute_to_string(attr)
}

/// Refuse library code anywhere inside `item` that depends on `test`: a `cfg` or `cfg_attr`
/// on any nested node, or a `cfg!` or `cfg` attribute in any macro's tokens.
/// Each macro library code calls, and each identifier in its macros' tokens, into `names`.
fn scan(cfg: &Cfg, item: &ast::Item, names: &mut std::collections::HashSet<rustc_span::Symbol>) -> Result<(), Refusal> {
	let mut scanner = Scanner {
		cfg,
		refusal: None,
		names,
	};
	scanner.visit_item(item);
	scanner.refusal.map_or(Ok(()), Err)
}

struct Scanner<'a> {
	cfg: &'a Cfg,
	refusal: Option<Refusal>,
	names: &'a mut std::collections::HashSet<rustc_span::Symbol>,
}

impl<'ast> Visitor<'ast> for Scanner<'_> {
	fn visit_attribute(&mut self, attr: &'ast ast::Attribute) {
		if self.refusal.is_none()
			&& let Err(refusal) = check_attr(self.cfg, attr)
		{
			self.refusal = Some(refusal);
		}
	}

	fn visit_mac_call(&mut self, mac: &'ast ast::MacCall) {
		let tokens = mac.args.tokens.clone();
		self.names
			.extend(mac.path.segments.first().map(|segment| segment.ident.name));
		idents(&tokens, self.names);
		let is_cfg = mac.path.segments.len() == 1 && mac.path.segments[0].ident.name == sym::cfg;
		if self.refusal.is_none() && ((is_cfg && mentions_test(&tokens)) || cfg_test_in(&tokens)) {
			self.refusal = Some(format!(
				"`{}!` reads `cfg(test)` in library code",
				rustc_ast_pretty::pprust::path_to_string(&mac.path)
			));
		}
		visit::walk_mac(self, mac);
	}

	fn visit_item(&mut self, item: &'ast ast::Item) {
		if let ItemKind::MacroDef(ident, def) = &item.kind
			&& self.refusal.is_none()
			&& cfg_test_in(&def.body.tokens)
		{
			self.refusal = Some(format!("`macro_rules! {ident}` reads `cfg(test)`"));
		}
		if let ItemKind::MacroDef(_, def) = &item.kind {
			idents(&def.body.tokens, self.names);
		}
		visit::walk_item(self, item);
	}
}

/// Whether `tokens` hold `cfg`, `cfg!`, or `cfg_attr` applied to a group that names `test`.
fn cfg_test_in(tokens: &TokenStream) -> bool {
	let trees: Vec<&TokenTree> = tokens.iter().collect();
	for (i, tree) in trees.iter().enumerate() {
		match tree {
			TokenTree::Token(token, _) => {
				let Some((ident, _)) = token.ident() else { continue };
				if ident.name != sym::cfg && ident.name != sym::cfg_attr {
					continue;
				}
				let mut next = trees.get(i + 1);
				if let Some(TokenTree::Token(bang, _)) = next
					&& bang.kind == TokenKind::Bang
				{
					next = trees.get(i + 2);
				}
				if let Some(TokenTree::Delimited(_, _, Delimiter::Parenthesis, inner)) = next
					&& mentions_test(inner)
				{
					return true;
				}
			}
			TokenTree::Delimited(_, _, _, inner) => {
				if cfg_test_in(inner) {
					return true;
				}
			}
		}
	}
	false
}

fn mentions_test(tokens: &TokenStream) -> bool {
	tokens.iter().any(|tree| match tree {
		TokenTree::Token(token, _) => token.ident().is_some_and(|(ident, _)| ident.name == sym::test),
		TokenTree::Delimited(_, _, _, inner) => mentions_test(inner),
	})
}

fn idents(tokens: &TokenStream, names: &mut std::collections::HashSet<rustc_span::Symbol>) {
	for tree in tokens.iter() {
		match tree {
			TokenTree::Token(token, _) => names.extend(token.ident().map(|(ident, _)| ident.name)),
			TokenTree::Delimited(_, _, _, inner) => idents(inner, names),
		}
	}
}
