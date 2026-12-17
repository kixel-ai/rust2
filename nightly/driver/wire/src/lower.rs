//! Use serde's own attribute normalization on cfg-expanded items, pairing each field
//! with the compiler's type so aliases and imports cannot change its interpretation.
use super::*;
use collect::{path, site};
use quote::ToTokens;
use rust2_wire::{Field, Layout, Record, Shape, Tag, Tagged};
use rustc_middle::ty::{self, AdtDef, Ty, TyCtxt};
use rustc_span::def_id::DefId;
use serde_derive_internals::{
	Ctxt, Derive,
	ast::{self, Style},
	attr::TagType,
	name::MultiName,
};

struct Lower<'a, 'tcx> {
	tcx: TyCtxt<'tcx>,
	input: bool,
	adapters: &'a adapters::Adapters<'a>,
	deps: &'a mut BTreeMap<String, Dependency>,
	docs: BTreeMap<String, String>,
}

pub fn definition<'tcx>(
	tcx: TyCtxt<'tcx>,
	target: AdtDef<'tcx>,
	imp: DefId,
	dir: Direction,
	source: &str,
	deps: &mut BTreeMap<String, Dependency>,
	adapters: &adapters::Adapters,
) -> Result<Definition, String> {
	let id = target.did();
	let adt = tcx
		.type_of(imp)
		.instantiate_identity()
		.skip_norm_wip()
		.ty_adt_def()
		.expect("collected ADT");
	let error = |msg: &str| format!("{}: {}: {msg}", site(tcx, id), path(tcx, id));
	let item = syn::parse_str::<syn::DeriveInput>(source).map_err(|e| error(&e.to_string()))?;
	let input = dir == Direction::Input;
	let cx = Ctxt::new();
	let data = ast::Container::from_ast(
		&cx,
		&item,
		if input { Derive::Deserialize } else { Derive::Serialize },
		&syn::parse_quote!(__private),
	);
	cx.check().map_err(|e| error(&e.to_string()))?;
	let data = data.ok_or_else(|| error("unsupported derive"))?;
	let mut lower = Lower {
		tcx,
		input,
		adapters,
		deps,
		docs: BTreeMap::new(),
	};
	lower.document(id, String::new());
	let attrs = &data.attrs;
	if !matches!(attrs.identifier(), serde_derive_internals::attr::Identifier::No) {
		return Err(error("unsupported serde identifier"));
	}
	let shape = if if input {
		attrs.type_from().is_some() || attrs.type_try_from().is_some()
	} else {
		attrs.type_into().is_some()
	} {
		// The derive's Deserialize::deserialize or Into::into call carries the resolved
		// intermediate type, even if the attribute spells it through an alias.
		let mut intermediate = None;
		for method in tcx.associated_items(imp).in_definition_order().filter(|m| m.is_fn()) {
			let types = tcx.typeck(method.def_id.expect_local());
			for (_, ty) in types.node_types().items_in_stable_order() {
				if let ty::FnDef(def, args) = ty.kind() {
					let name = path(tcx, *def);
					if input
						&& matches!(
							name.as_str(),
							"serde_core::de::Deserialize::deserialize" | "serde::de::Deserialize::deserialize"
						) {
						intermediate = args.skip_binder().types().next();
					}
					if !input && name == "core::convert::Into::into" {
						intermediate = args.skip_binder().types().nth(1);
					}
				}
			}
		}
		let value = lower.ty(
			intermediate.ok_or_else(|| error("cannot resolve serde conversion"))?,
			id,
		)?;
		let value = Box::new(value);
		if !input {
			Shape::Into(value)
		} else if attrs.type_try_from().is_some() {
			Shape::TryFrom(value)
		} else {
			Shape::From(value)
		}
	} else {
		match data.data {
			ast::Data::Struct(style, fields) => {
				let body = lower.fields(adt.non_enum_variant(), target.non_enum_variant(), style, &fields, attrs)?;
				match attrs.tag() {
					TagType::External => body,
					TagType::Internal { .. } if input => body,
					TagType::Internal { tag } => Shape::Enum(
						Tag::Internal(tag.clone()),
						Tagged {
							variants: BTreeMap::from([(lower.name(attrs.name()), body)]),
							other: None,
						},
					),
					_ => return Err(error("unsupported struct tag")),
				}
			}
			ast::Data::Enum(variants) => {
				let mut named = Tagged {
					variants: BTreeMap::new(),
					other: None,
				};
				let mut ordered = Vec::new();
				for (variant, def) in variants.iter().zip(adt.variants().iter()) {
					let a = &variant.attrs;
					if if input {
						a.skip_deserializing()
					} else {
						a.skip_serializing()
					} {
						continue;
					}
					if if input {
						a.deserialize_with().is_some()
					} else {
						a.serialize_with().is_some()
					} {
						return Err(format!("{}: unsupported variant codec", site(tcx, def.def_id)));
					}
					let name = lower.name(a.name());
					let target = if adt == target {
						def
					} else {
						target
							.variants()
							.iter()
							.find(|v| v.name == def.name)
							.ok_or_else(|| error("unknown remote variant"))?
					};
					lower.document(target.def_id, name.clone());
					let body = lower.fields(def, target, variant.style, &variant.fields, attrs)?;
					if a.untagged() && !matches!(variant.style, Style::Newtype) {
						return Err(format!("{}: unsupported untagged variant", site(tcx, def.def_id)));
					}
					if a.untagged() || matches!(attrs.tag(), TagType::None) {
						ordered.push(body);
						continue;
					}
					if a.other() && !a.skip_deserializing() {
						named.other = Some(name.clone());
					}
					let mut keys = BTreeSet::from([name]);
					if input {
						keys.extend(a.aliases().iter().map(|n| n.value.clone()));
					}
					for key in keys {
						if named.variants.insert(key.clone(), body.clone()).is_some() {
							return Err(error(&format!("duplicate variant {key}")));
						}
					}
				}
				let tagged = match attrs.tag() {
					TagType::External => Shape::Enum(Tag::External, named),
					TagType::Internal { tag } => Shape::Enum(Tag::Internal(tag.clone()), named),
					TagType::Adjacent { tag, content } => Shape::Enum(
						Tag::Adjacent {
							tag: tag.clone(),
							content: content.clone(),
							deny_unknown_fields: input && attrs.deny_unknown_fields(),
						},
						named,
					),
					TagType::None => Shape::Untagged(std::mem::take(&mut ordered)),
				};
				if ordered.is_empty() {
					tagged
				} else {
					ordered.insert(0, tagged);
					Shape::Untagged(ordered)
				}
			}
		}
	};
	let shape = match adapters.auth {
		Some(auth) => auth.refine(&path(tcx, id), dir, shape).map_err(|e| error(&e))?,
		None => shape,
	};
	Ok(Definition {
		parameters: item.generics.type_params().map(|p| p.ident.to_string()).collect(),
		docs: lower.docs,
		shape,
	})
}

impl<'tcx> Lower<'_, 'tcx> {
	fn name(&self, name: &MultiName) -> String {
		if self.input {
			name.deserialize_name()
		} else {
			name.serialize_name()
		}
		.value
		.clone()
	}
	fn document(&mut self, id: DefId, key: String) {
		let docs = self
			.tcx
			.hir_attrs(self.tcx.local_def_id_to_hir_id(id.expect_local()))
			.iter()
			.filter_map(|a| {
				rustc_ast::attr::AttributeExt::doc_str_and_fragment_kind(a).map(|(s, ..)| s.as_str().trim().to_owned())
			})
			.collect::<Vec<_>>()
			.join("\n");
		if !docs.is_empty() {
			self.docs.insert(key, docs);
		}
	}
	fn fields(
		&mut self,
		def: &ty::VariantDef,
		target: &ty::VariantDef,
		style: Style,
		fields: &[ast::Field<'_>],
		container: &serde_derive_internals::attr::Container,
	) -> Result<Shape, String> {
		let mut record = Record {
			layout: Layout::Object,
			fields: BTreeMap::new(),
			deny_unknown_fields: container.deny_unknown_fields(),
		};
		let mut flattened = Vec::new();
		let mut positions = Vec::new();
		let mut tuple = Vec::new();
		let mut required_items = 0;
		let mut keys = BTreeSet::new();
		for (f, field) in fields.iter().zip(def.fields.iter()) {
			let id = field.did;
			let a = &f.attrs;
			if container.transparent() && !a.transparent() {
				continue;
			}
			if if self.input {
				a.skip_deserializing()
			} else {
				a.skip_serializing()
			} {
				continue;
			}
			let name = self.name(a.name());
			// Attributes and adapter spans belong to the mirror, public docs to the target.
			let documented = if def.def_id == target.def_id {
				Some(field)
			} else {
				target.fields.iter().find(|f| f.name == field.name)
			};
			if let Some(field) = documented {
				self.document(field.did, format!("{}.{name}", target.name));
			}
			let adapter = if self.input {
				a.deserialize_with()
			} else {
				a.serialize_with()
			};
			let value = if let Some(adapter) = adapter {
				let function = adapter.to_token_stream().to_string().replace(' ', "");
				// serde_derive_internals supplies this path for borrowed Cow<str>
				// without a field codec. Never trust the spelling of a user adapter.
				if self.input
					&& function == "_serde::__private::de::borrow_cow_str"
					&& f.original.attrs.iter().filter(|a| a.path().is_ident("serde")).all(|a| {
						a.parse_args_with(syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated)
							.is_ok_and(|args| {
								args.iter()
									.all(|m| !m.path().is_ident("with") && !m.path().is_ident("deserialize_with"))
							})
					}) {
					Shape::Scalar("string".into())
				} else {
					let adapter = self
						.adapters
						.resolve(self.tcx, id, &function, self.input)
						.ok_or_else(|| format!("{}: unsupported serde adapter {function}", site(self.tcx, id)))?;
					let ty = self.tcx.type_of(id).instantiate_identity().skip_norm_wip();
					match adapter {
						adapters::Adapter::Shape(value) => value,
						adapters::Adapter::Object => object::only(self.ty(ty, id)?),
						adapters::Adapter::Entries => hang::entries(self.ty(ty, id)?, self.input)
							.ok_or_else(|| format!("{}: unsupported entry map", site(self.tcx, id)))?,
						adapters::Adapter::Contract(key, def, contract) => {
							let krate = def.krate;
							self.deps.insert(
								key.into(),
								Dependency {
									site: site(self.tcx, id),
									origin: Origin::Contract(self.tcx.stable_crate_id(krate).as_u64()),
								},
							);
							contract
						}
						adapters::Adapter::Identity => self.ty(ty, id)?,
						adapters::Adapter::Present | adapters::Adapter::OptionalObject => {
							let Shape::Nullable(inner) = self.ty(ty, id)? else {
								return Err(format!("{}: expected Option for present", site(self.tcx, id)));
							};
							if matches!(adapter, adapters::Adapter::OptionalObject) {
								object::only(*inner)
							} else {
								*inner
							}
						}
						adapters::Adapter::Field(predicate) => Shape::Checked {
							predicate: predicate.into(),
							value: Box::new(self.ty(ty, id)?),
						},
					}
				}
			} else {
				self.ty(self.tcx.type_of(id).instantiate_identity().skip_norm_wip(), id)?
			};
			if container.transparent() {
				return Ok(value);
			}
			// An absent Option key can become None, but a missing array
			// element needs an explicit field or container default.
			let needs_slot = container.default().is_none() && a.default().is_none();
			if !matches!(style, Style::Struct) {
				if !self.input && a.skip_serializing_if().is_some() {
					return Err(format!("{}: conditional tuple field", site(self.tcx, id)));
				}
				if !self.input || needs_slot {
					required_items = tuple.len() + 1;
				}
				tuple.push(value);
				continue;
			}
			let aliases = if self.input {
				a.aliases()
					.iter()
					.map(|n| n.value.clone())
					.filter(|n| n != &name)
					.collect()
			} else {
				BTreeSet::new()
			};
			// A with/deserialize_with field rejects a missing key before calling the adapter,
			// even when the adapter accepts null through deserialize_option.
			let required = if self.input {
				needs_slot && (adapter.is_some() || !matches!(value, Shape::Nullable(_)))
			} else {
				a.skip_serializing_if().is_none()
			};
			// Only the outer None disappears. Some(None) can still emit null.
			let value = match value {
				Shape::Nullable(inner) if !self.input && !required && self.adapters.skips_none(self.tcx, id) => *inner,
				value => value,
			};
			let field = Field {
				value,
				required,
				aliases,
			};
			if a.flatten() {
				flattened.push(field);
			} else {
				if self.input {
					positions.push(name.clone());
					if needs_slot {
						required_items = positions.len();
					}
				}
				for key in field.aliases.iter().chain([&name]) {
					if !keys.insert(key.clone()) {
						return Err(format!("{}: duplicate key {key}", site(self.tcx, id)));
					}
				}
				record.fields.insert(name, field);
			}
		}
		Ok(match style {
			Style::Unit => Shape::Unit,
			Style::Newtype if tuple.is_empty() && self.tcx.def_kind(def.def_id) == rustc_hir::def::DefKind::Variant => {
				Shape::Unit
			}
			Style::Newtype => Shape::Newtype(Box::new(
				tuple
					.pop()
					.ok_or_else(|| format!("{}: skipped newtype", site(self.tcx, def.def_id)))?,
			)),
			Style::Tuple => Shape::Tuple {
				items: tuple,
				required: required_items,
			},
			Style::Struct if flattened.is_empty() => {
				// Adjacent and untagged struct variants use Serde's untagged
				// visitor, which has no visit_seq. An internal tag consumes
				// the first element and forwards the remaining sequence.
				if self.input
					&& (self.tcx.def_kind(def.def_id) == rustc_hir::def::DefKind::Struct
						|| matches!(container.tag(), TagType::External | TagType::Internal { .. }))
				{
					record.layout = Layout::ObjectOrArray {
						fields: positions,
						required: required_items,
					};
				}
				Shape::Record(record)
			}
			Style::Struct => Shape::Flatten(record, flattened),
		})
	}
	fn ty(&mut self, ty: Ty<'tcx>, id: DefId) -> Result<Shape, String> {
		let tcx = self.tcx;
		let unsupported = || format!("{}: unsupported wire type {ty}", site(tcx, id));
		Ok(match ty.kind() {
			ty::Bool | ty::Int(_) | ty::Uint(_) | ty::Float(_) | ty::Char => Shape::Scalar(ty.to_string()),
			ty::Str => Shape::Scalar("string".into()),
			ty::Param(p) => Shape::Parameter(p.name.to_string()),
			ty::Ref(_, inner, _) => self.ty(*inner, id)?,
			ty::Slice(inner) => Shape::Sequence(Box::new(self.ty(*inner, id)?)),
			ty::Array(inner, n) => Shape::Array(
				Box::new(self.ty(*inner, id)?),
				n.try_to_target_usize(tcx).ok_or_else(unsupported)?,
			),
			ty::Tuple(items) if items.is_empty() => Shape::Unit,
			ty::Tuple(items) => Shape::Tuple {
				items: items.iter().map(|item| self.ty(item, id)).collect::<Result<_, _>>()?,
				required: items.len(),
			},
			ty::Adt(adt, args) => {
				let name = path(tcx, adt.did());
				let input = self.input;
				let mut arg = |index| self.ty(args.type_at(index), id).map(Box::new);
				match name.as_str() {
					"serde_core::de::ignored_any::IgnoredAny" | "serde::de::ignored_any::IgnoredAny" if input => {
						Shape::Ignored
					}
					"core::net::socket_addr::SocketAddr" => Shape::Scalar("socket-address".into()),
					"alloc::string::String" => Shape::Scalar("string".into()),
					"core::num::nonzero::NonZero" => Shape::Scalar(format!("NonZero<{}>", args.type_at(0))),
					"core::option::Option" => Shape::Nullable(arg(0)?),
					"alloc::vec::Vec"
					| "alloc::collections::vec_deque::VecDeque"
					| "alloc::collections::btree::set::BTreeSet"
					| "std::collections::hash::set::HashSet" => Shape::Sequence(arg(0)?),
					"sqlx_core::types::json::Json" if !adt.did().is_local() => *arg(0)?,
					"alloc::boxed::Box" | "alloc::sync::Arc" | "alloc::rc::Rc" => *arg(0)?,
					"alloc::borrow::Cow" => *arg(1)?,
					"serde_json::map::Map"
					| "alloc::collections::btree::map::BTreeMap"
					| "std::collections::hash::map::HashMap" => Shape::Map(arg(0)?, arg(1)?),
					"bytes::bytes::Bytes" | "bytes::bytes_mut::BytesMut" => adapters::bytes(self.input, None),
					"uuid::Uuid" if !self.input => adapters::uuid("hyphenated", false),
					"uuid::Uuid"
					| "url::Url"
					| "chrono::datetime::DateTime"
					| "chrono::naive::date::NaiveDate"
					| "chrono::naive::datetime::NaiveDateTime"
					| "jiff::timestamp::Timestamp"
					| "jiff::zoned::Zoned"
					| "serde_json::value::Value" => Shape::Scalar(name),
					_ => {
						let krate = adt.did().krate;
						let origin = if adt.did().is_local() {
							Origin::Local
						} else if tcx.crate_name(krate).as_str() == "time" {
							Origin::Time(
								tcx.used_crate_source(krate)
									.paths()
									.map(|p| p.canonicalize().map_err(|e| format!("{}: {e}", site(tcx, id))))
									.collect::<Result<_, _>>()?,
							)
						} else {
							Origin::External(tcx.stable_crate_id(krate).as_u64())
						};
						let site = site(tcx, id);
						if self.deps.get(&name).is_some_and(|dep| dep.origin != origin) {
							return Err(format!("{site}: ambiguous workspace type {name}"));
						}
						self.deps.insert(name.clone(), Dependency { site, origin });
						Shape::Reference(name, args.types().map(|t| self.ty(t, id)).collect::<Result<_, _>>()?)
					}
				}
			}
			_ => return Err(unsupported()),
		})
	}
}

pub fn boundary<'tcx>(
	tcx: TyCtxt<'tcx>,
	ty: Ty<'tcx>,
	id: DefId,
	dir: Direction,
	deps: &mut BTreeMap<String, Dependency>,
	adapters: &adapters::Adapters,
) -> Result<Shape, String> {
	Lower {
		tcx,
		input: dir == Direction::Input,
		adapters,
		deps,
		docs: BTreeMap::new(),
	}
	.ty(ty, id)
}
