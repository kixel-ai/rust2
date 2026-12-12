//! `cfg` predicates evaluated twice, without and with `test`, against the session's other cfgs.

use rustc_ast::{self as ast, LitKind, MetaItemInner, MetaItemKind};
use rustc_session::config::Cfg;
use rustc_span::sym;

/// A predicate's value in the library's build and in its test build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Value {
	pub lib: bool,
	pub test: bool,
}

impl Value {
	const fn both(value: bool) -> Self {
		Self {
			lib: value,
			test: value,
		}
	}
}

/// The value of `#[cfg(pred)]`'s predicate, or the predicate if it is not one this evaluates.
pub fn eval<'a>(cfg: &Cfg, pred: &'a MetaItemInner) -> Result<Value, &'a MetaItemInner> {
	match pred {
		MetaItemInner::Lit(lit) => match lit.kind {
			LitKind::Bool(value) => Ok(Value::both(value)),
			_ => Err(pred),
		},
		MetaItemInner::MetaItem(item) => {
			let Some(name) = item.ident().map(|ident| ident.name) else {
				return Err(pred);
			};
			match &item.kind {
				MetaItemKind::Word if name == sym::test => Ok(Value { lib: false, test: true }),
				MetaItemKind::Word => Ok(Value::both(cfg.contains(&(name, None)))),
				MetaItemKind::NameValue(lit) => match lit.kind {
					LitKind::Str(value, _) => Ok(Value::both(cfg.contains(&(name, Some(value))))),
					_ => Err(pred),
				},
				MetaItemKind::List(list) => {
					let values = list
						.iter()
						.map(|inner| eval(cfg, inner))
						.collect::<Result<Vec<_>, _>>()?;
					match name {
						sym::all => Ok(Value {
							lib: values.iter().all(|v| v.lib),
							test: values.iter().all(|v| v.test),
						}),
						sym::any => Ok(Value {
							lib: values.iter().any(|v| v.lib),
							test: values.iter().any(|v| v.test),
						}),
						sym::not if values.len() == 1 => Ok(Value {
							lib: !values[0].lib,
							test: !values[0].test,
						}),
						_ => Err(pred),
					}
				}
			}
		}
	}
}

/// The predicate of a `#[cfg(..)]` or `#[cfg_attr(..)]` attribute.
pub fn predicate(attr: &ast::Attribute) -> Option<MetaItemInner> {
	if !(attr.has_name(sym::cfg) || attr.has_name(sym::cfg_attr)) {
		return None;
	}
	attr.meta_item_list()?.into_iter().next()
}

/// The combined value of an item's `#[cfg]` attributes.
pub fn of_item(cfg: &Cfg, attrs: &[ast::Attribute]) -> Result<Value, String> {
	let mut value = Value::both(true);
	for attr in attrs.iter().filter(|a| a.has_name(sym::cfg)) {
		let Some(pred) = predicate(attr) else {
			return Err("a `#[cfg]` without a predicate".to_owned());
		};
		let v = eval(cfg, &pred).map_err(|_| "a `#[cfg]` predicate it cannot evaluate".to_owned())?;
		value.lib &= v.lib;
		value.test &= v.test;
	}
	Ok(value)
}
