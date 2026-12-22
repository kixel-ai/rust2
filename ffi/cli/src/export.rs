//! The export past collection, which rust2-extract hands rust2-ffi once it has the API: its
//! census, or its bindings and the errors each generator finds in it.

use std::collections::BTreeMap;
use std::path::Path;

use rust2_ir::extract::{ApiStamp, CallbackContext, CallbackReply, CallbackRequest, Mode, ReportDto, config::env};
use rust2_ir::facts::Proofs;
use rust2_ir::ir::{self, Api};
use rust2_ir::report::{Refusal, Why};
use rust2_ir::span::{Session, session};
use rust2_ir::{API_FILE, Diagnostic, Names, SourceSpan, Target};

use crate::{census, glue};
use rust2_c::abi::Abi;

struct Diagnostics {
	earlier: bool,
	list: Vec<Diagnostic>,
}

impl Diagnostics {
	fn push(&mut self, diagnostic: Diagnostic) {
		self.list.push(diagnostic);
	}
	fn failed(&self) -> bool {
		self.earlier || !self.list.is_empty()
	}
}

/// The child never writes the final API. Only the extractor has its original spans.
pub(crate) fn callback() -> Result<(), String> {
	let path = std::env::var_os(env::CONTEXT).ok_or("missing callback context")?;
	let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
	let ctx: CallbackContext = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
	// Imports carry on-disk source locations. Read them before switching the
	// request codec to the live compiler's span handles.
	let mut imported = Vec::new();
	if let Mode::Export { imports, .. } = &ctx.mode {
		for path in imports {
			imported.push((path.clone(), Target::read(path)?));
		}
	}
	session(Session::generator(), || {
		let mut input = Vec::new();
		std::io::Read::read_to_end(&mut std::io::stdin().lock(), &mut input).map_err(|e| e.to_string())?;
		let request: CallbackRequest = serde_json::from_slice(&input).map_err(|e| e.to_string())?;
		let reply = match (request, ctx.mode) {
			(
				CallbackRequest::Census {
					api,
					mut report,
					lib,
					locations,
				},
				Mode::Census { .. },
			) => {
				let at = |span: SourceSpan| {
					let id = span.session_id();
					locations
						.get(&id)
						.cloned()
						.ok_or_else(|| format!("missing census location for session span {id}"))
				};
				CallbackReply::Census {
					text: census_of(&api, &mut report, &lib, &at)?,
				}
			}
			(
				CallbackRequest::Export {
					target,
					cargo,
					baseline,
					proofs,
					has_errors,
				},
				Mode::Export {
					out, reuse, committed, ..
				},
			) => {
				let mut diagnostics = Diagnostics {
					earlier: has_errors,
					list: Vec::new(),
				};
				let job = Job {
					target,
					cargo: &cargo,
					out: &out,
					reuse: &reuse,
					extract: &ctx.extract_exe,
					baseline: baseline.map(|b| *b),
					proofs: committed.then_some(proofs),
					imports: imported,
				};
				let (write_api, error) = match export(job, &mut diagnostics) {
					Ok(stamp) => (stamp, None),
					Err(err) => (None, Some(err)),
				};
				CallbackReply::Export {
					diagnostics: diagnostics.list,
					write_api,
					error,
				}
			}
			_ => return Err("callback request does not match context".into()),
		};
		let mut output = std::io::BufWriter::new(std::io::stdout().lock());
		serde_json::to_writer(&mut output, &reply).map_err(|e| e.to_string())?;
		std::io::Write::flush(&mut output).map_err(|e| e.to_string())
	})
}

struct Job<'a> {
	target: Target,
	cargo: &'a rust2_ir::Cargo,
	out: &'a Path,
	reuse: &'a Path,
	extract: &'a Path,
	baseline: Option<rust2_ir::extract::Baseline>,
	/// What each target's check proved, if the baseline is the committed one, whose facts must
	/// hold too.
	proofs: Option<BTreeMap<String, Proofs>>,
	imports: Vec<(std::path::PathBuf, Target)>,
}

fn census_of(
	api: &Api,
	report: &mut ReportDto,
	lib: &str,
	at: &dyn Fn(SourceSpan) -> Result<String, String>,
) -> Result<String, String> {
	let abi = Abi::new(api, lib);
	// A binding still using lent handles can block the whole export.
	let lent: Vec<Refusal<String>> = (lent_refusals(&abi).into_iter())
		.map(|(kind, function, _)| Refusal {
			path: function.shown[1..].join("::"),
			kind: kind.into(),
			span: function.span,
			why: vec![Why {
				construct: rust2_ir::help::STD_REF.into(),
				detail: String::new(),
				note: None,
			}],
		})
		.collect();
	let mut carried = api.clone();
	(carried.records.iter_mut().map(|r| &mut r.methods))
		.chain(carried.enums.iter_mut().map(|e| &mut e.methods))
		.chain(carried.objects.iter_mut().map(|o| &mut o.methods))
		.chain([&mut carried.functions])
		.for_each(|functions| functions.retain(|f| !f.strict));
	// So does what Swift refuses.
	let (api, swift) = swift_refused(&carried, lib);
	report.refusals.extend(swift);
	report.refusals.extend(lent);
	census::render(&api, report, &abi.clashes, at)
}

/// Without a baseline or an error, an export of the same inputs as the last one into its
/// directory, whose files are all as it wrote them, writes only its API again: the checks
/// it skips passed on those inputs, as the last export recorded them only once all had.
fn export(job: Job<'_>, diagnostics: &mut Diagnostics) -> Result<Option<ApiStamp>, String> {
	let Job {
		mut target,
		out,
		cargo,
		reuse,
		extract,
		baseline,
		proofs,
		imports,
	} = job;
	target.rules = rust2_c::abi::RULES;
	let lib = &cargo.facade.lib;
	let prefix = rust2_c::abi::prefix(lib).expect("checked before collecting");
	for (path, mut lower) in imports {
		let owner = lower
			.names
			.as_ref()
			.and_then(|n| n.get("C"))
			.and_then(|n| n.get("prefix"))
			.ok_or_else(|| format!("{} has no C prefix", path.display()))?;
		let local = owner.strip_prefix(&format!("{prefix}_")).unwrap_or(owner);
		// Check the imported contract at the path the generated facade assigned it.
		// Indices stay local to each API. The baseline checker maps them by name.
		let api = &mut lower.api;
		let methods = api
			.records
			.iter_mut()
			.flat_map(|r| &mut r.methods)
			.chain(api.enums.iter_mut().flat_map(|e| &mut e.methods))
			.chain(api.objects.iter_mut().flat_map(|o| &mut o.methods))
			.chain(api.callbacks.iter_mut().flat_map(|c| &mut c.methods));
		let rebase = |item: &mut Vec<String>| {
			if item.first() == Some(owner) {
				item.splice(..1, [prefix.clone(), local.to_owned()]);
			}
			// Concrete generic arguments in shown paths are qualified Rust
			// names, including nested arguments and method instantiations.
			let root = format!("{owner}::");
			for segment in item.iter_mut().filter(|s| s.contains('<')) {
				let mut rebased = String::new();
				let mut rest = segment.as_str();
				while let Some((before, after)) = rest.split_once(&root) {
					rebased.push_str(before);
					if before.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | ':')) {
						rebased.push_str(&root);
					} else {
						rebased.push_str(&format!("{prefix}::{local}::"));
					}
					rest = after;
				}
				rebased.push_str(rest);
				*segment = rebased;
			}
		};
		for f in api.functions.iter_mut().chain(methods) {
			rebase(&mut f.path);
			rebase(&mut f.shown);
			f.home.outside += 1;
		}
		for (path, shown) in api
			.records
			.iter_mut()
			.map(|r| (&mut r.path, &mut r.shown))
			.chain(api.enums.iter_mut().map(|e| (&mut e.path, &mut e.shown)))
			.chain(api.objects.iter_mut().map(|o| (&mut o.path, &mut o.shown)))
		{
			rebase(path);
			rebase(shown);
		}
		for path in api
			.constants
			.iter_mut()
			.map(|c| &mut c.path)
			.chain(api.callbacks.iter_mut().map(|c| &mut c.path))
		{
			rebase(path);
		}
		for home in api
			.records
			.iter_mut()
			.map(|r| &mut r.home)
			.chain(api.enums.iter_mut().map(|e| &mut e.home))
			.chain(api.objects.iter_mut().map(|o| &mut o.home))
			.chain(api.callbacks.iter_mut().map(|c| &mut c.home))
			.chain(api.constants.iter_mut().map(|c| &mut c.home))
		{
			home.outside += 1;
		}
		if let Some(change) = crate::lock::breaks(api, lower.rules, &target.api, &prefix).first() {
			return Err(format!("--import {}: {}", path.display(), change.what));
		}
	}
	let (reuse, go) = match &baseline {
		None if !diagnostics.failed() => {
			let go = glue::go_module(out, &prefix)?;
			let inputs = crate::reuse::Inputs {
				target: &target,
				cargo,
				out,
				resolved: rust2_c::glue::resolve(out)?,
				go: &go,
			};
			match crate::reuse::Reuse::new(reuse.to_path_buf(), &inputs, extract)?
				.check(out, &glue::Owned::of(out, &prefix))?
			{
				crate::reuse::Checked::Reused(names) => {
					return Ok(Some(ApiStamp {
						rules: target.rules,
						names,
					}));
				}
				crate::reuse::Checked::Stale(reuse) => (Some(reuse), Some(go)),
			}
		}
		_ => (None, None),
	};
	let api = &target.api;
	let abi = Abi::new(api, lib);
	for (name, (first, first_span), (second, second_span)) in &abi.clashes {
		let what = format!("rust2-ffi: {second} and {first} are both `{name}` in C");
		diagnostics.push(Diagnostic::new(Some(*second_span), what).note(Some(*first_span), format!("{first} is here")));
	}
	// Swift exports the API without what takes a JNI value, which only Kotlin passes, or a
	// JavaScript object, which only the web binding holds.
	let rest = api.only(ir::Function::native);
	for refusal in rust2_swift::refusals(&abi.only(&rest, ir::Function::native)) {
		let what = format!(
			"rust2-ffi: cannot export {} `{}`: {}",
			refusal.kind,
			refusal.function.shown[1..].join("::"),
			refusal.why
		);
		let mut err = Diagnostic::new(Some(refusal.function.span), what);
		if let Some(help) = rust2_ir::help::of(refusal.construct) {
			err = err.help(help);
		}
		diagnostics.push(err);
	}
	for (kind, function, why) in lent_refusals(&abi) {
		let what = format!(
			"rust2-ffi: cannot export {kind} `{}`: {why}",
			function.shown[1..].join("::")
		);
		let help = rust2_ir::help::of(rust2_ir::help::STD_REF).expect("a note for each construct");
		diagnostics.push(Diagnostic::new(Some(function.span), what).help(help));
	}
	for (constant, why) in rust2_c::gate::refusals(api) {
		let targets = api.named(constant.on).join(", ");
		let what = format!(
			"rust2-ffi: cannot export const `{}`, only on {targets}: {why}",
			constant.path.join("::")
		);
		diagnostics.push(Diagnostic::new(Some(constant.span), what));
	}
	let can_generate = !diagnostics.failed();
	// Read and validated once before comparing either compatibility layer.
	let baseline = match baseline {
		None => None,
		Some((_, Err(err))) => {
			diagnostics.push(Diagnostic::new(None, format!("rust2-ffi: the baseline: {err}")));
			return Ok(None);
		}
		Some((path, Ok(base))) if base.rules > target.rules => {
			let what = format!(
				"rust2-ffi: the baseline {} follows the C ABI's rules {}, which a later rust2-ffi wrote; this one follows {}",
				path.display(),
				base.rules,
				target.rules
			);
			diagnostics.push(Diagnostic::new(None, what));
			return Ok(None);
		}
		Some((path, Ok(base))) if base.package != target.package => {
			let what = format!(
				"rust2-ffi: the baseline {} is package `{}`'s API, not `{}`'s",
				path.display(),
				base.package,
				target.package
			);
			diagnostics.push(Diagnostic::new(None, what));
			return Ok(None);
		}
		Some((path, Ok(base))) => Some((path, base)),
	};
	let structure_kept = (baseline.as_ref())
		.is_none_or(|(path, base)| locked(diagnostics, lib, path, base, &abi, Layer::Structure(proofs.as_ref())));
	// A baseline without names fails the export, but the generators still run, so their
	// own refusals show now rather than after the baseline is exported again.
	let names = baseline.as_ref().map(|(_, base)| baseline_names(diagnostics, base));
	let names_complete = names.is_none_or(|names| names.is_some());
	let baseline = baseline.as_ref().zip(names.flatten());
	if !can_generate {
		return Ok(None);
	}
	let go = match go {
		Some(go) => go,
		None => glue::go_module(out, &prefix)?,
	};
	let glue = glue::Crate {
		abi: &abi,
		cargo,
		go: &go,
	};
	let generated = glue.generate(out)?;
	if let Some(((path, _), _)) = &baseline {
		generated.check_baseline(path)?;
	}
	let names_kept = baseline.is_none_or(|((path, base), names)| {
		locked(
			diagnostics,
			lib,
			path,
			base,
			&abi,
			Layer::Names(names, &generated.names),
		)
	});
	if !structure_kept || !names_complete || !names_kept {
		return Ok(None);
	}
	let hashed = (reuse.as_ref())
		.map(|_| crate::reuse::hashed(out, generated.files()))
		.transpose()?;
	let names = generated.write()?;
	if let (Some(reuse), Some(files)) = (reuse, hashed) {
		reuse.record(files, &names)?;
	}
	Ok(Some(ApiStamp {
		rules: target.rules,
		names,
	}))
}

/// The baseline's binding names, or an error if it lacks any language's. A baseline from
/// before names were kept still has its structure checked first, so its re-export accepts
/// no break that check would have reported.
fn baseline_names<'b>(diagnostics: &mut Diagnostics, base: &'b Target) -> Option<&'b Names> {
	let Some(names) = &base.names else {
		let what = "rust2-ffi: the baseline lacks binding names; export it again with this rust2-ffi";
		diagnostics.push(Diagnostic::new(None, what));
		return None;
	};
	if ["C++", "Kotlin", "Swift", "Go", "Python"]
		.iter()
		.any(|language| !names.contains_key(*language))
	{
		let what = "rust2-ffi: the baseline lacks a binding's name table; export it again with this rust2-ffi";
		diagnostics.push(Diagnostic::new(None, what));
		return None;
	}
	Some(names)
}

/// One layer of a baseline an export keeps.
enum Layer<'a> {
	/// The API's structure, and with each target's proofs, the facts a committed baseline proves.
	Structure(Option<&'a BTreeMap<String, Proofs>>),
	/// The baseline's binding names, and the names the generators made.
	Names(&'a Names, &'a Names),
}

/// Compare `layer` against the baseline at `path`, giving whether the export keeps it.
fn locked(
	diagnostics: &mut Diagnostics,
	lib: &str,
	path: &Path,
	base: &Target,
	abi: &Abi<'_>,
	layer: Layer<'_>,
) -> bool {
	let (breaks, losses) = match layer {
		Layer::Structure(proofs) => {
			let breaks = crate::lock::breaks(&base.api, base.rules, abi.api, lib);
			let losses = proofs.map(|proofs| crate::lock::losses(&base.api, abi.api, lib, proofs, &breaks));
			(breaks, losses.unwrap_or_default())
		}
		Layer::Names(then, now) => (crate::lock::name_breaks(then, now, &base.api, abi), Vec::new()),
	};
	let help = |what: &str| {
		format!(
			"to accept the {what}, export with --no-baseline and replace {} with the export's {API_FILE}",
			path.display()
		)
	};
	for b in &breaks {
		let what = format!("rust2-ffi: the API breaks the baseline at {}", b.what);
		let span = (!b.span.is_dummy()).then_some(b.span);
		diagnostics.push(Diagnostic::new(span, what).help(help("break")));
	}
	for loss in &losses {
		let what = format!("rust2-ffi: {}", loss.what);
		// The library has no span of its own, so its loss points at what caused it.
		let at = [loss.span].into_iter().chain(loss.notes.iter().map(|(span, _)| *span));
		let span = at.into_iter().find(|span| !span.is_dummy());
		let mut err = Diagnostic::new(span, what);
		for (span, note) in &loss.notes {
			err = err.note((!span.is_dummy()).then_some(*span), note.clone());
		}
		err = err.note(None, "losing a fact is no semver break: callers still compile");
		diagnostics.push(err.help(help("loss")));
	}
	breaks.is_empty() && losses.is_empty()
}

/// Functions that need checked references in every binding, and any missing C twin.
fn lent_refusals<'a>(abi: &Abi<'a>) -> Vec<(&'static str, &'a ir::Function, String)> {
	let api = abi.api;
	let records =
		(api.records.iter().enumerate()).map(|(i, r)| (Some(rust2_c::abi::Ty::Struct(abi.record(i))), &r.methods));
	let enums = (api.enums.iter().enumerate()).map(|(i, e)| (Some(abi.ty(&ir::Type::Enum(i))), &e.methods));
	let objects = (api.objects.iter().enumerate()).map(|(i, o)| {
		let owner = rust2_c::abi::Ty::Handle {
			name: abi.object(i),
			constant: false,
		};
		(Some(owner), &o.methods)
	});
	let functions = std::iter::once((None, &api.functions));
	(records.chain(enums).chain(objects).chain(functions))
		.flat_map(|(owner, functions)| functions.iter().map(move |f| (owner.clone(), f)))
		.filter(|(_, function)| function.strict)
		.map(|(owner, function)| {
			let kind = match owner {
				Some(_) => "method",
				None => "fn",
			};
			let mut why = String::from(
				"returned borrow of an object that is not Clone, which bindings still using lent handles cannot carry without `std_ref`",
			);
			if let Some(uncarried) = uncarried(abi, function, owner.as_ref()) {
				why.push_str(&format!(", and C cannot return it either, as {uncarried}"));
			}
			(kind, function, why)
		})
		.collect()
}

/// Why C's `_ref` twin of `function`, a method of `owner` if it has one, returns no `std_ref`
/// of the borrow it returns, if it does not: the first of what [`Abi::twin`] requires that
/// it lacks.
fn uncarried(abi: &Abi<'_>, function: &ir::Function, owner: Option<&rust2_c::abi::Ty>) -> Option<String> {
	let twin = abi.twin(function, owner);
	let (_, (returned, lenders, _)) = function
		.slots()
		.enumerate()
		.find(|(n, (_, _, strict))| *strict && !twin.as_ref().is_some_and(|t| t.returns[*n].is_some()))?;
	// Why a borrow of `ty` crosses as no `std_ref`, if it does not.
	let unref = |ty: &ir::Type| match ty {
		ir::Type::Ref(m, inner) if abi.referent(inner, *m).is_some() => None,
		ir::Type::Ref(_, inner) => match **inner {
			ir::Type::Object(i) => {
				(abi.unrefable(i)).map(|why| format!("`{}` is {why}", abi.api.objects[i].shown[1..].join("::")))
			}
			_ => Some("this type has no checked borrow conversion".to_string()),
		},
		_ => Some("it is not a top-level reference".to_string()),
	};
	for lender in lenders {
		let (name, why) = match lender {
			ir::Arg::Receiver => {
				let object = match owner {
					Some(rust2_c::abi::Ty::Handle { name, .. }) => {
						(abi.types_named(name).iter()).find_map(|ty| match ty {
							ir::Type::Object(i) => Some(*i),
							_ => None,
						})
					}
					_ => None,
				};
				let why = match object {
					Some(i) => unref(&ir::Type::Ref(ir::Mutability::Not, Box::new(ir::Type::Object(i)))),
					None => owner
						.and_then(|owner| abi.value_named(owner))
						.and_then(|value| unref(&ir::Type::Ref(ir::Mutability::Not, Box::new(value)))),
				};
				("self", why)
			}
			ir::Arg::Param(n) => {
				let param = &function.params[*n];
				let why = match param.interned {
					true => Some(
						"an interned `&str` or `&[u8]` is a leaked copy, which no buffer's borrow ends".to_string(),
					),
					false => unref(&param.ty),
				};
				(param.name.as_str(), why)
			}
			ir::Arg::Unpassed => return Some("it borrows an input C does not pass".to_string()),
			ir::Arg::Static => continue,
		};
		if let Some(why) = why {
			return Some(format!("it borrows `{name}`, which crosses as no `std_ref`: {why}"));
		}
	}
	let returned = match returned {
		ir::Type::Option(inner) => inner,
		ok => ok,
	};
	if let Some(why) = unref(returned) {
		return Some(format!("what it returns crosses as no `std_ref`: {why}"));
	}
	Some("it has no `_ref` twin that can return this borrow".to_string())
}

/// `api` without what Swift refuses, and each it refuses as a census refusal: to a fixed
/// point, since leaving out a function that throws an object bare can make that object
/// noncopyable, refusing another that throws it inside a value. Swift exports the API
/// without what takes a JNI value or a JavaScript object, as the export does.
fn swift_refused(api: &Api, lib: &str) -> (Api, Vec<Refusal<String>>) {
	let mut api = api.clone();
	let mut refused = Vec::new();
	loop {
		let abi = Abi::new(&api, lib);
		let rest = api.only(ir::Function::native);
		// A function refused for each of several reasons is one refusal of them all, its
		// reasons in a row. A field's accessors are apart from a method of its name.
		let mut found: Vec<(bool, Refusal<String>)> = Vec::new();
		for r in rust2_swift::refusals(&abi.only(&rest, ir::Function::native)) {
			let why = Why {
				construct: r.construct.into(),
				detail: String::new(),
				note: None,
			};
			let path = r.function.shown[1..].join("::");
			let field = matches!(r.function.access, ir::Access::Field { .. });
			match found.last_mut() {
				Some((was, last)) if *was == field && last.path == path => last.why.push(why),
				_ => found.push((
					field,
					Refusal {
						path,
						kind: r.kind.into(),
						span: r.function.span,
						why: vec![why],
					},
				)),
			}
		}
		if found.is_empty() {
			return (api, refused);
		}
		let gone: std::collections::HashSet<(bool, &str)> =
			found.iter().map(|(field, r)| (*field, r.path.as_str())).collect();
		let keep = |methods: &mut Vec<ir::Function>| {
			methods.retain(|f| {
				let field = matches!(f.access, ir::Access::Field { .. });
				!gone.contains(&(field, f.shown[1..].join("::").as_str()))
			})
		};
		api.records.iter_mut().for_each(|r| keep(&mut r.methods));
		api.enums.iter_mut().for_each(|e| keep(&mut e.methods));
		api.objects.iter_mut().for_each(|o| keep(&mut o.methods));
		keep(&mut api.functions);
		refused.extend(found.into_iter().map(|(_, r)| r));
	}
}

#[cfg(test)]
mod tests {
	use proc_macro2::{Delimiter, TokenStream, TokenTree};

	use rust2_ir::help::{BOTH, NOT_INFERRED, UNHELD};

	/// Each string literal's value, which `tokens` holds at `i`, if it is one.
	fn string(tokens: &[TokenTree], i: usize) -> Option<String> {
		let TokenTree::Literal(lit) = tokens.get(i)? else {
			return None;
		};
		let text = lit.to_string();
		Some(text.strip_prefix('"')?.strip_suffix('"')?.to_string())
	}

	/// Every construct `source` names: the first argument of `why(..)`, the value of a
	/// `construct:` field, the arms of a `let construct = match`, and what `left_out.insert`
	/// takes.
	fn constructs(stream: TokenStream, found: &mut Vec<String>) {
		let tokens: Vec<TokenTree> = stream.into_iter().collect();
		for (i, token) in tokens.iter().enumerate() {
			match token {
				TokenTree::Ident(ident) if ident == "why" => {
					if let Some(TokenTree::Group(group)) = tokens.get(i + 1)
						&& group.delimiter() == Delimiter::Parenthesis
					{
						let inner: Vec<TokenTree> = group.stream().into_iter().collect();
						found.extend(string(&inner, 0));
					}
				}
				TokenTree::Ident(ident) if ident == "construct" => {
					// `construct: "a" | "b"` in a struct or a pattern.
					if matches!(tokens.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == ':') {
						let mut at = i + 2;
						while let Some(value) = string(&tokens, at) {
							found.push(value);
							match tokens.get(at + 1) {
								Some(TokenTree::Punct(p)) if p.as_char() == '|' => at += 2,
								_ => break,
							}
						}
					}
					// `let construct = match .. { .. => "a", .. }`.
					if matches!(tokens.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == '=')
						&& matches!(tokens.get(i + 2), Some(TokenTree::Ident(m)) if m == "match")
						&& let Some(TokenTree::Group(arms)) = tokens[i + 3..]
							.iter()
							.find(|t| matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace))
					{
						let arms: Vec<TokenTree> = arms.stream().into_iter().collect();
						for (j, arm) in arms.iter().enumerate() {
							if matches!(arm, TokenTree::Punct(p) if p.as_char() == '>')
								&& matches!(arms.get(j.wrapping_sub(1)), Some(TokenTree::Punct(p)) if p.as_char() == '=')
							{
								found.extend(string(&arms, j + 1));
							}
						}
					}
				}
				TokenTree::Ident(ident) if ident == "left_out" => {
					if let Some(TokenTree::Group(group)) = tokens.get(i + 3)
						&& group.delimiter() == Delimiter::Parenthesis
					{
						let inner: Vec<TokenTree> = group.stream().into_iter().collect();
						found.extend(string(&inner, inner.len().wrapping_sub(1)));
					}
				}
				TokenTree::Group(group) => constructs(group.stream(), found),
				_ => {}
			}
		}
	}

	/// Every construct the collector or Swift refuses an item for has a note saying how to
	/// change the facade, so a new construct lands with its note.
	#[test]
	fn every_refusal_has_help() {
		let mut found = vec![BOTH.to_string(), rust2_ir::help::STD_REF.to_string()];
		for source in [
			include_str!("../../../nightly/extract/src/collect.rs"),
			include_str!("../../swift/src/lib.rs"),
		] {
			let stream: TokenStream = source.parse().expect("the source tokenizes");
			constructs(stream, &mut found);
		}
		// A sanity floor: the scan must still find the constructs it reads.
		assert!(found.len() > 100, "the scan found {} constructs", found.len());
		let missing: Vec<&String> = found
			.iter()
			.filter(|c| !UNHELD.contains(&c.as_str()) && c.as_str() != NOT_INFERRED && rust2_ir::help::of(c).is_none())
			.collect();
		assert!(missing.is_empty(), "no `help` for the constructs {missing:?}");
	}
}
