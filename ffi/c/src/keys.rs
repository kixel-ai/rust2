//! The keys the API lock knows each binding's names by: an item's kind and Rust path, as the
//! config names it, independent of the name a language gives it, which each generator records
//! here as it names the item.

use std::collections::BTreeMap;

use crate::abi::Abi;
use crate::ir::{Access, Function, Type};

/// A generator's names for exported types, translated from C keys to stable item keys.
pub fn types(abi: &Abi<'_>, classes: &std::collections::HashMap<String, String>) -> BTreeMap<String, String> {
	let api = abi.api;
	let records = api.records.iter().enumerate().map(|(i, r)| (abi.record(i), &r.shown));
	let enums = api
		.enums
		.iter()
		.enumerate()
		.map(|(i, e)| (abi.enumeration(i), &e.shown));
	let objects = api.objects.iter().enumerate().map(|(i, o)| (abi.object(i), &o.shown));
	let callbacks = api
		.callbacks
		.iter()
		.enumerate()
		.map(|(i, c)| (abi.callback(i), &c.path));
	records
		.chain(enums)
		.chain(objects)
		.chain(callbacks)
		.filter_map(|(c, path)| classes.get(&c).map(|name| (type_key(path), name.clone())))
		.collect()
}

/// Record names made for enum variants by a generator's collision rules.
///
/// `variant` gives a variant's name by its enum's C name and its Rust name, if it has one.
pub fn variants(abi: &Abi<'_>, names: &mut BTreeMap<String, String>, variant: impl Fn(&str, &str) -> Option<String>) {
	for (i, e) in abi.api.enums.iter().enumerate() {
		for v in &e.variants {
			if let Some(name) = variant(&abi.enumeration(i), &v.name) {
				self::variant(names, &e.shown, &v.name, &name);
			}
		}
	}
}

/// Record the name a binding gives the field `field` of the record at `owner`.
pub fn field(names: &mut BTreeMap<String, String>, owner: &[String], field: &str, name: &str) {
	names.insert(field_key(owner, field), name.to_string());
}

/// The key [`field`] records the name of the field `field` of the record at `owner` under.
pub fn field_key(owner: &[String], field: &str) -> String {
	format!("{} / field {field}", type_key(owner))
}

/// Record the name a binding gives the variant `variant` of the enum at `owner`.
pub fn variant(names: &mut BTreeMap<String, String>, owner: &[String], variant: &str, name: &str) {
	names.insert(format!("{} / variant {variant}", type_key(owner)), name.to_string());
}

/// Record the name a binding gives the field `field` of the data variant `variant`.
pub fn variant_field(names: &mut BTreeMap<String, String>, owner: &[String], variant: &str, field: &str, name: &str) {
	let key = format!("{} / variant {variant} / field {field}", type_key(owner));
	names.insert(key, name.to_string());
}

/// Record the name a binding gives the member of the std trait `t`, such as `Clone`, on the
/// type at `owner`, keyed by the trait, since each exports one member a binding names.
pub fn trait_member(names: &mut BTreeMap<String, String>, owner: &[String], t: &str, name: &str) {
	names.insert(format!("{} / {t}", type_key(owner)), name.to_string());
}

/// Record the name a binding gives the tuple of `elements`, keyed by its Rust spelling.
pub(crate) fn tuple(names: &mut BTreeMap<String, String>, abi: &Abi<'_>, elements: &[Type], name: &str) {
	let key = format!("tuple {}", abi.spell(&Type::Tuple(elements.to_vec())));
	names.insert(key, name.to_string());
}

/// Record the final public name of a function or field accessor.
pub fn function(names: &mut BTreeMap<String, String>, function: &Function, name: &str) {
	names.insert(function_key(function), name.to_string());
}

/// The shared exception identity after references lose ownership. `Abi::key` already folds
/// references and borrowed strings everywhere but a tuple, which `Abi::spell` spells itself.
pub fn error_key(abi: &Abi<'_>, ty: &Type) -> String {
	fn owned(ty: &Type) -> Type {
		match ty {
			Type::Ref(_, inner) => owned(inner),
			Type::Tuple(elements) => Type::Tuple(elements.iter().map(owned).collect()),
			ty => ty.clone(),
		}
	}
	format!("error {}", abi.spell(&owned(ty)))
}

/// Record `name`, the exception class an error of type `err` throws as, which the language
/// holds as `native`. One error key may name several classes, as Kotlin's `UShortArray` and
/// `List<UShort>` both spell `vec_u16`, so each is known by its native type too: a type
/// added beside it adds a class rather than renaming one, and a class that loses its name to
/// it is a rename. The key alone names the last, as a baseline from before knew it. A
/// generator's spelling of `native` may change, so the lock's name check holds the key alone, or a
/// native type gone from it, kept while any class of the key still bears its name.
pub fn exception(names: &mut BTreeMap<String, String>, abi: &Abi<'_>, err: &Type, native: &str, name: &str) {
	let key = error_key(abi, err);
	names.insert(format!("{key} / as {native}"), name.to_string());
	names.insert(key, name.to_string());
}

/// Record `name`, the exception class an error of type `err` still lent throws as, which
/// holds the borrow the language spells `native`: apart from the class of an owned one, whose
/// name the key alone holds where both are thrown.
pub fn lent_exception(names: &mut BTreeMap<String, String>, abi: &Abi<'_>, err: &Type, native: &str, name: &str) {
	let key = error_key(abi, err);
	names.insert(format!("{key} / lent as {native}"), name.to_string());
	names.entry(key).or_insert_with(|| name.to_string());
}

/// A type's key: one for every kind, so a type that becomes another kind is changed.
pub fn type_key(path: &[String]) -> String {
	format!("type {}", path.join("::"))
}

/// A function or accessor identity, independent of its generated name.
pub fn function_key(function: &Function) -> String {
	let kind = match function.access {
		Access::Field { set: false, .. } => "get",
		Access::Field { set: true, .. } => "set",
		_ => "fn",
	};
	format!("{kind} {}", function.shown.join("::"))
}
