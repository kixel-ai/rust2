//! Inline contracts for the handwritten codecs at the moq-auth wire pin.
//! Check the resolved methods and delegated helpers, independently of unrelated
//! items, doc comments, formatting, and the surrounding derived records.
use super::*;
use adapters::Adapter;
use collect::path;
use rust2_wire::{Field, Layout, Record, Shape};
use rustc_hir::def::DefKind;
use rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};
use rustc_middle::ty::TyCtxt;
use rustc_span::{SourceFileHash, SourceFileHashAlgorithm, def_id::LOCAL_CRATE};

pub struct Verified(BTreeSet<&'static str>);

fn group(name: &str) -> Option<&'static str> {
	Some(match name {
		"wire::seconds::serialize" | "wire::seconds::serialize_ceil" | "wire::seconds::deserialize" => "seconds",
		"wire::revalidate::serialize" | "wire::revalidate::deserialize" => "revalidate",
		"access::Access::serialize"
		| "access::Access::deserialize"
		| "access::Access::serialize_as"
		| "access::Access::deserialize_as"
		| "access::Capped" => "access",
		"wire::alias::read"
		| "wire::alias::written"
		| "wire::alias::Written::serialize"
		| "wire::alias::List::serialize"
		| "wire::alias::List::deserialize"
		| "wire::alias::Role::serialize"
		| "wire::alias::Role::deserialize"
		| "wire::alias::Publish::serialize"
		| "wire::alias::Publish::deserialize"
		| "wire::alias::ReadPublish"
		| "wire::alias::WrittenPublish" => "alias",
		"grant::Link::serialize" | "grant::Link::deserialize" | "grant::Link::as_str" | "grant::Link::from_str" => {
			"link"
		}
		"lease::Reason::serialize" | "lease::Reason::deserialize" | "lease::Reason::as_str" => "reason",
		"refusal::root" | "refusal::tier" | "tier::validate" => "refusal",
		"key::serialize_base64url"
		| "key::serialize_base64url_optional"
		| "key::deserialize_base64url"
		| "key::deserialize_base64url_optional"
		| "key::decode_base64url"
		| "key::serialize_operations"
		| "key::deserialize_rsa_private"
		| "key::RSA_PRIVATE_FIELDS"
		| "key::Key::serialize"
		| "key::Key::deserialize" => "key",
		"set::KeySet::serialize" | "set::KeySet::deserialize" => "set",
		"wire::Grants::decode"
		| "wire::written"
		| "wire::Claims::from"
		| "wire::Scope::from"
		| "claims::Claims::try_from"
		| "claims::Scope::try_from"
		| "path::normalize" => "documents",
		"wire::Grant::from"
		| "grant::Grant::try_from"
		| "wire::alias::Role::is_unset"
		| "wire::alias::Publish::is_unset"
		| "access::Access::is_unset" => "grant",
		"rate::Rate::from_bps" | "rate::Rate::try_from" | "rate::Rate::MAX" => "rate",
		"token_id::TokenId::decode" | "token_id::TokenId::try_from" | "token_id::TokenId::MAX_LENGTH" => "id",
		_ => return None,
	})
}

fn tokens(source: &str) -> String {
	let mut result = String::new();
	let mut start = 0;
	for token in tokenize(source, FrontmatterAllowed::No) {
		let end = start + token.len as usize;
		if !matches!(
			token.kind,
			TokenKind::Whitespace | TokenKind::LineComment { .. } | TokenKind::BlockComment { .. }
		) {
			result.push_str(&source[start..end]);
			result.push('\0');
		}
		start = end;
	}
	result
}

impl Verified {
	pub fn resolve(tcx: TyCtxt<'_>, items: &BTreeMap<String, String>) -> Option<Self> {
		if tcx.crate_name(LOCAL_CRATE).as_str() != "moq_auth" {
			return None;
		}
		let mut groups: BTreeMap<_, Vec<_>> = BTreeMap::new();
		for (name, item) in items {
			if let Some(name) = name.strip_prefix("moq_auth::")
				&& let Some(key) = group(name)
			{
				groups.entry(key).or_default().push((name.to_owned(), tokens(item)));
			}
		}
		for local in tcx.hir_body_owners() {
			let id = local.to_def_id();
			if !matches!(
				tcx.def_kind(id),
				DefKind::Fn | DefKind::AssocFn | DefKind::Const | DefKind::AssocConst
			) || tcx.def_span(id).from_expansion()
			{
				continue;
			}
			let name = if let Some(imp) = tcx.impl_of_assoc(id) {
				let ty = tcx.type_of(imp).instantiate_identity().skip_norm_wip();
				let Some(adt) = ty.ty_adt_def() else { continue };
				format!("{}::{}", path(tcx, adt.did()), tcx.item_name(id))
			} else {
				path(tcx, id)
			};
			let Some(name) = name.strip_prefix("moq_auth::") else {
				continue;
			};
			let Some(key) = group(name) else { continue };
			let span = tcx.hir_span_with_body(tcx.local_def_id_to_hir_id(local));
			let source = tcx.sess.source_map().span_to_snippet(span).ok()?;
			groups.entry(key).or_default().push((name.to_owned(), tokens(&source)));
		}
		let mut verified = BTreeSet::new();
		for (key, mut bodies) in groups {
			bodies.sort();
			let digest =
				SourceFileHash::new_in_memory(SourceFileHashAlgorithm::Sha256, serde_json::to_vec(&bodies).ok()?);
			let expected = match key {
				"access" => "sha256=6cd6f0975d3b6df2ac77382ab59eba8a9401b268030f2a1c0237959dad5cea50",
				"alias" => "sha256=49f7faf1a3441a74dc8dab6053f12cae8d6a85c7bdecd868adc5e0293ba143c4",
				"documents" => "sha256=db893ef0799d010d9356fb229f6932a913c7912771b1f572a6173c51c8cadcaf",
				"grant" => "sha256=7fd7560ae952153d4cc3bbfcfbef1db6d5eb0b69e7b94d1c0b93096d0ba46480",
				"id" => "sha256=ee8476e76ac5a7154ad1aff2cbafcfb081e5e7b2c26c6b8dcc6d0bf103636d36",
				"key" => "sha256=01799e29a3a93c018d067d226d927fe75ec221d45c765e4116928d4dcbe8d80b",
				"link" => "sha256=1e9cbbcb3954f7c5b0f3fda104f35a1ca967c09c6877259394851e932e753ddc",
				"rate" => "sha256=72ad186a43054a2f7aba53d296a77982d18e8ab1f410f27092e8a2c20e735e55",
				"reason" => "sha256=92b66fab178ee746f93fa23054be6d361e9059cca62e3022da9a90e4b225d79d",
				"refusal" => "sha256=49cd8330a6ec2b2b0febe60d25b4c8a490b7212660873aff7568609d1ecf1efd",
				"revalidate" => "sha256=62dbda11cc2d36cb8858b3a6ebc4ce1ddc0eb28763533aee1827af16687a77c5",
				"seconds" => "sha256=f7906fe98fb02a42440a2f12a80a150edb04961da81b36ca17ca7a23700c43ef",
				"set" => "sha256=c11c403d3964fcce152953d65dee97f219765b8e44b561cf9521f55f62ac620a",
				_ => continue,
			};
			if digest.to_string() == expected {
				verified.insert(key);
			}
		}
		Some(Self(verified))
	}

	// These are DefId paths from calls inside Serde's per-field expansion.
	pub fn adapter(&self, path: &str) -> Option<Adapter> {
		let name = path.strip_prefix("moq_auth::")?;
		if !self.0.contains(group(name)?) {
			return None;
		}
		// These serializers write null for None. Only the field knows if Serde
		// skips that call. Their readers reject null even when the key is optional.
		let nullable = |name| Adapter::Shape(Shape::Nullable(Box::new(scalar(name))));
		Some(match name {
			"wire::seconds::deserialize" => Adapter::Shape(scalar("unix-seconds-wall")),
			"wire::seconds::serialize" => nullable("unix-seconds-wall"),
			"wire::seconds::serialize_ceil" => nullable("unix-seconds-rounded"),
			"wire::revalidate::deserialize" => Adapter::Shape(scalar("u64")),
			"wire::revalidate::serialize" => nullable("u64"),
			"refusal::root" => nullable("string"),
			"refusal::tier" => nullable("moq-tier"),
			"key::serialize_base64url" => Adapter::Shape(scalar("base64url-unpadded")),
			"key::serialize_base64url_optional" => nullable("base64url-unpadded"),
			"key::deserialize_base64url" | "key::deserialize_base64url_optional" => {
				Adapter::Shape(scalar("base64url-nonempty"))
			}
			"key::serialize_operations" => Adapter::Field("nonempty"),
			"key::deserialize_rsa_private" => Adapter::Field("rsa-private-all-or-none-no-oth"),
			_ => return None,
		})
	}

	// Keep the derive's references and conversion direction. These predicates
	// apply to public documents, not to their more permissive intermediates.
	pub fn refine(&self, name: &str, direction: Direction, shape: Shape) -> Result<Shape, String> {
		let input = direction == Direction::Input;
		let (contract, predicate) = match name {
			"moq_auth::rate::Rate" => ("rate", "positive-safe-integer"),
			"moq_auth::token_id::TokenId" => ("id", "moq-token-id"),
			"moq_auth::claims::Claims" | "moq_auth::claims::Scope" if input => ("documents", "moq-legacy-or-current"),
			"moq_auth::claims::Claims" | "moq_auth::claims::Scope" => ("documents", "moq-written-claims"),
			"moq_auth::grant::Grant" if input => ("grant", "moq-link-peer-consistent"),
			"moq_auth::grant::Grant" => ("grant", "moq-written-grant"),
			_ => return Ok(shape),
		};
		if !self.0.contains(contract) {
			return Err(format!("unverified {contract} conversion"));
		}
		Ok(checked(predicate, shape))
	}

	pub fn manual(
		&self,
		name: &str,
		direction: Direction,
		deps: &mut BTreeMap<String, Dependency>,
		site: String,
	) -> Option<Definition> {
		let input = direction == Direction::Input;
		let mut reference = |name: &str| {
			let name = format!("moq_auth::{name}");
			deps.insert(
				name.clone(),
				Dependency {
					origin: Origin::Local,
					site: site.clone(),
				},
			);
			Shape::Reference(name, vec![])
		};
		let method = if input { "deserialize" } else { "serialize" };
		let ty = name.strip_prefix("moq_auth::")?;
		if !self.0.contains(group(&format!("{ty}::{method}"))?)
			|| (ty == "wire::alias::Role" && !self.0.contains("access"))
		{
			return None;
		}
		let shape = match ty {
			"wire::alias::Written" | "wire::alias::List" => prefixes(input, true),
			"access::Access" | "wire::alias::Role" | "wire::alias::Publish" => {
				let list = if name == "moq_auth::access::Access" {
					prefixes(input, false)
				} else {
					reference(if input {
						"wire::alias::List"
					} else {
						"wire::alias::Written"
					})
				};
				let rate = reference("rate::Rate");
				let mut forms = BTreeSet::from([list.clone()]);
				let path = ("path", list.clone());
				let cap = ("rate", rate);
				forms.insert(object([path.clone(), cap.clone()], true));
				if name == "moq_auth::wire::alias::Publish" {
					// A publish object must carry a rate or exclusions (or both).
					let excluded = ("exclude_hidden", if input { list } else { checked("nonempty", list) });
					forms.insert(object([path.clone(), excluded.clone()], true));
					forms.insert(object([path, cap, excluded], true));
				}
				Shape::Union(forms)
			}
			"grant::Link" => scalar("moq-link"),
			"lease::Reason" => scalar("string"),
			"key::Key" => {
				let jwk = Box::new(reference("key::Jwk"));
				if input { Shape::TryFrom(jwk) } else { Shape::Into(jwk) }
			}
			"set::KeySet" => {
				let keys = Shape::Sequence(Box::new(reference("key::Key")));
				let set = object([("keys", keys)], false);
				if input { Shape::TryFrom(Box::new(set)) } else { set }
			}
			_ => return None,
		};
		Some(Definition {
			shape,
			parameters: vec![],
			docs: BTreeMap::new(),
		})
	}
}

fn object<const N: usize>(fields: [(&str, Shape); N], deny_unknown_fields: bool) -> Shape {
	Shape::Record(Record {
		layout: Layout::Object,
		fields: fields
			.into_iter()
			.map(|(key, value)| {
				(
					key.into(),
					Field {
						value,
						required: true,
						aliases: BTreeSet::new(),
					},
				)
			})
			.collect(),
		deny_unknown_fields,
	})
}

fn scalar(name: &str) -> Shape {
	Shape::Scalar(name.into())
}

fn checked(predicate: &str, value: Shape) -> Shape {
	Shape::Checked {
		predicate: predicate.into(),
		value: Box::new(value),
	}
}

fn prefixes(input: bool, aliases: bool) -> Shape {
	let member = match (aliases, input) {
		(false, _) => "moq-prefix",
		(true, true) => "moq-prefix-or-subtree",
		(true, false) => "moq-subtree",
	};
	let list = Shape::Sequence(Box::new(scalar(member)));
	if input {
		list
	} else {
		checked("moq-reduced-prefixes", list)
	}
}
