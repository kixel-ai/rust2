//! The ADT file: every struct, enum, and union of a library, as its `lib` compile defined them,
//! so an overlay can build each one itself with its fields' visibility mapped, before rustc's
//! decoder would intern the library's own definition.
//!
//! rustc interns one `AdtDef` per `DefId`, and its decoder reads a field's visibility straight
//! from the library's tables rather than through the `visibility` query. The overlay's
//! `adt_def` provider therefore never runs the decoder's: it interns its own definition from
//! this file first, which every later lookup of the type then shares.

use std::collections::HashMap;
use std::path::PathBuf;

use rustc_abi::{Align, Integer, IntegerType, ReprFlags, ReprOptions, Size};
use rustc_data_structures::fingerprint::Fingerprint;
use rustc_hashes::Hash64;
use rustc_hir::Safety;
use rustc_hir::def::{CtorKind, DefKind};
use rustc_middle::ty::{self, AdtDef, AdtKind, FieldDef, RestrictionKind, TyCtxt, VariantDef, VariantDiscr};
use rustc_span::Symbol;
use rustc_span::def_id::{DefId, DefPathHash};
use serde::{Deserialize, Serialize};

/// The file beside a library's rlib `lib<crate><extra-filename>.rlib`, as `<crate><extra-filename>.adts`.
pub fn path(tcx: TyCtxt<'_>) -> PathBuf {
	tcx.output_filenames(()).with_extension("adts")
}

/// The ADT file a library at `rlib` was compiled with.
pub fn beside(rlib: &std::path::Path) -> Option<PathBuf> {
	let stem = rlib.file_stem()?.to_str()?.strip_prefix("lib")?;
	Some(rlib.with_file_name(format!("{stem}.adts")))
}

#[derive(Serialize, Deserialize)]
struct Adt {
	did: Hash,
	kind: Kind,
	repr: Repr,
	variants: Vec<Variant>,
	/// Why the overlay cannot build it, for a feature this file does not carry.
	unsupported: Option<String>,
}

type Hash = (u64, u64);

#[derive(Clone, Copy, Serialize, Deserialize)]
enum Kind {
	Struct,
	Union,
	Enum,
}

#[derive(Serialize, Deserialize)]
struct Repr {
	/// The discriminant's integer: its size in bytes, or none for `isize`/`usize`, and its sign.
	int: Option<(Option<u64>, bool)>,
	align: Option<u64>,
	pack: Option<u64>,
	flags: u8,
	seed: u64,
}

#[derive(Serialize, Deserialize)]
struct Variant {
	name: String,
	did: Option<Hash>,
	/// The constructor, and whether it is a function rather than a constant.
	ctor: Option<(bool, Hash)>,
	discr: Discr,
	fields: Vec<Field>,
	non_exhaustive: bool,
}

#[derive(Serialize, Deserialize)]
enum Discr {
	Explicit(Hash),
	Relative(u32),
}

#[derive(Serialize, Deserialize)]
struct Field {
	did: Hash,
	name: String,
	unsafe_field: bool,
	value: Option<Hash>,
}

fn hash(tcx: TyCtxt<'_>, did: DefId) -> Hash {
	let (a, b) = tcx.def_path_hash(did).0.split();
	(a.as_u64(), b.as_u64())
}

/// Every local struct, enum, and union, as JSON.
pub fn dump(tcx: TyCtxt<'_>) -> String {
	let adts: Vec<Adt> = tcx
		.hir_crate_items(())
		.definitions()
		.filter(|def| matches!(tcx.def_kind(*def), DefKind::Struct | DefKind::Enum | DefKind::Union))
		.map(|def| describe(tcx, tcx.adt_def(def)))
		.collect();
	serde_json::to_string(&adts).expect("serializable")
}

fn describe(tcx: TyCtxt<'_>, adt: AdtDef<'_>) -> Adt {
	let mut unsupported = None;
	let repr = adt.repr();
	if repr.scalable.is_some() {
		unsupported = Some("a scalable vector".to_owned());
	}
	let int = repr.int.map(|int| match int {
		IntegerType::Pointer(signed) => (None, signed),
		IntegerType::Fixed(int, signed) => (Some(int.size().bytes()), signed),
	});
	let variants = adt
		.variants()
		.iter()
		.map(|variant| Variant {
			name: variant.name.to_string(),
			did: adt.is_enum().then(|| hash(tcx, variant.def_id)),
			ctor: variant.ctor.map(|(kind, did)| (kind == CtorKind::Fn, hash(tcx, did))),
			discr: match variant.discr {
				VariantDiscr::Explicit(did) => Discr::Explicit(hash(tcx, did)),
				VariantDiscr::Relative(n) => Discr::Relative(n),
			},
			fields: variant
				.fields
				.iter()
				.map(|field| {
					if !matches!(field.mut_restriction, RestrictionKind::Unrestricted) {
						unsupported = Some(format!("the restricted field `{}`", field.name));
					}
					Field {
						did: hash(tcx, field.did),
						name: field.name.to_string(),
						unsafe_field: field.safety == Safety::Unsafe,
						value: field.value.map(|did| hash(tcx, did)),
					}
				})
				.collect(),
			non_exhaustive: variant.is_field_list_non_exhaustive(),
		})
		.collect();
	Adt {
		did: hash(tcx, adt.did()),
		kind: match adt.adt_kind() {
			AdtKind::Struct => Kind::Struct,
			AdtKind::Union => Kind::Union,
			AdtKind::Enum => Kind::Enum,
		},
		repr: Repr {
			int,
			align: repr.align.map(Align::bytes),
			pack: repr.pack.map(Align::bytes),
			flags: repr.flags.bits(),
			seed: repr.field_shuffle_seed.as_u64(),
		},
		variants,
		unsupported,
	}
}

fn resolve(tcx: TyCtxt<'_>, hash: Hash) -> DefId {
	let fingerprint = Fingerprint::new(Hash64::new(hash.0), Hash64::new(hash.1));
	tcx.def_path_hash_to_def_id(DefPathHash(fingerprint))
		.unwrap_or_else(|| {
			tcx.dcx()
				.fatal("vango-driver: the library's ADT file names an item the library lacks")
		})
}

/// A library's ADTs, by their `DefPathHash`.
pub struct Adts(HashMap<Hash, Adt>);

impl Adts {
	pub fn parse(json: &str) -> serde_json::Result<Self> {
		let adts: Vec<Adt> = serde_json::from_str(json)?;
		Ok(Self(adts.into_iter().map(|adt| (adt.did, adt)).collect()))
	}

	/// Each ADT's `DefId` in the library.
	pub fn dids<'a, 'tcx>(&'a self, tcx: TyCtxt<'tcx>) -> impl Iterator<Item = DefId> + use<'a, 'tcx> {
		self.0.keys().map(move |&hash| resolve(tcx, hash))
	}

	/// Intern the library ADT `did` with each field's visibility passed through `vis`.
	pub fn build<'tcx>(
		&self,
		tcx: TyCtxt<'tcx>,
		did: DefId,
		vis: impl Fn(DefId) -> ty::Visibility<rustc_span::def_id::ModId>,
	) -> AdtDef<'tcx> {
		let resolve = |hash| resolve(tcx, hash);
		let Some(adt) = self.0.get(&hash(tcx, did)) else {
			tcx.dcx().fatal(format!(
				"vango-driver: the library's ADT file lacks `{}`",
				tcx.def_path_str(did)
			));
		};
		if let Some(why) = &adt.unsupported {
			tcx.dcx().fatal(format!(
				"vango-driver: `{}` has {why}, which an overlay cannot rebuild",
				tcx.def_path_str(did)
			));
		}
		let variants = adt
			.variants
			.iter()
			.map(|variant| {
				let fields = variant
					.fields
					.iter()
					.map(|field| {
						let field_did = resolve(field.did);
						FieldDef {
							did: field_did,
							name: Symbol::intern(&field.name),
							vis: vis(field_did),
							mut_restriction: RestrictionKind::Unrestricted,
							safety: if field.unsafe_field {
								Safety::Unsafe
							} else {
								Safety::Safe
							},
							value: field.value.map(resolve),
						}
					})
					.collect();
				VariantDef::new(
					Symbol::intern(&variant.name),
					variant.did.map(resolve),
					variant
						.ctor
						.map(|(func, hash)| (if func { CtorKind::Fn } else { CtorKind::Const }, resolve(hash))),
					match variant.discr {
						Discr::Explicit(hash) => VariantDiscr::Explicit(resolve(hash)),
						Discr::Relative(n) => VariantDiscr::Relative(n),
					},
					fields,
					did,
					None,
					variant.non_exhaustive,
				)
			})
			.collect();
		let repr = &adt.repr;
		let align = |bytes: u64| Align::from_bytes(bytes).expect("an alignment rustc encoded");
		let repr = ReprOptions {
			int: repr.int.map(|(size, signed)| match size {
				None => IntegerType::Pointer(signed),
				Some(bytes) => IntegerType::Fixed(
					Integer::from_size(Size::from_bytes(bytes)).expect("an integer size"),
					signed,
				),
			}),
			align: repr.align.map(align),
			pack: repr.pack.map(align),
			flags: ReprFlags::from_bits_retain(repr.flags),
			scalable: None,
			field_shuffle_seed: Hash64::new(repr.seed),
		};
		let kind = match adt.kind {
			Kind::Struct => AdtKind::Struct,
			Kind::Union => AdtKind::Union,
			Kind::Enum => AdtKind::Enum,
		};
		tcx.mk_adt_def(did, kind, variants, repr)
	}
}
