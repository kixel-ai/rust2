//! Handwritten boundaries in the pinned hang library and its path dependency.
use super::*;
use adapters::Adapter;
use rust2_wire::{Field, Layout, Record, Shape};
use verify::{Verified, checked, scalar};

use collect::path;
use rustc_middle::ty::{self, TyCtxt};
use rustc_span::def_id::DefId;

pub fn net_group(name: &str) -> Option<&'static str> {
	match name {
		"identity::Identity::from_str" | "identity::Identity::fmt" | "identity::check" | "identity::MAX_LEN" => {
			Some("identity")
		}
		"path::Path::serialize"
		| "path::Path::as_str"
		| "path::Path::new"
		| "path::Path::any_depth"
		| "path::Path::parts"
		| "path::Path::MAX_PARTS"
		| "path::Path::MAX_BYTES"
		| "path::validate"
		| "path::bound_depth"
		| "path::segments"
		| "path::parts::parts"
		| "path::parts::Parts::next"
		| "path::parts::escaped"
		| "path::Relative::serialize"
		| "path::Relative::deserialize"
		| "path::Relative::new"
		| "path::normalize_relative_segments" => Some("paths"),
		_ => None,
	}
}

pub fn group(name: &str) -> Option<&'static str> {
	Some(match name {
		"catalog::root::Catalog::serialize"
		| "catalog::root::Catalog::deserialize"
		| "catalog::root::Catalog::from"
		| "catalog::root::Catalog::from_value"
		| "catalog::root::Catalog::check_renditions"
		| "catalog::root::deserialize_strict"
		| "catalog::root::serialize_ext"
		| "catalog::root::RESERVED"
		| "catalog::VERSION"
		| "catalog::skipped::Probe::check"
		| "catalog::skipped::Probe::from_value"
		| "catalog::skipped::Lenient::deserialize"
		| "catalog::skipped::RootSeed::visit"
		| "catalog::skipped::SectionSeed::visit"
		| "catalog::skipped::EntriesSeed::visit"
		| "catalog::skipped::EntrySeed::visit" => "catalog",
		n if n.starts_with("catalog::skipped::Lenient::visit_") => "catalog",
		"catalog::deserialize_object"
		| "catalog::deserialize_some"
		| "catalog::NotNull::serialize_as"
		| "catalog::NotNull::deserialize_as" => "fields",
		"catalog::deserialize_entries"
		| "catalog::serialize_entries"
		| "catalog::reference::renamed_version"
		| "catalog::audio::layout::AudioLayout::check"
		| "catalog::include::Include::version"
		| "catalog::include::Include::check"
		| "catalog::include::Include::claims_version"
		| "catalog::Entry"
		| "catalog::reference::reference" => "entries",
		n if n.starts_with("catalog::")
			&& (n.ends_with("Config::check")
				|| n.ends_with("Config::version")
				|| n.ends_with("Config::claims_version")) =>
		{
			"entries"
		}
		"catalog::clock::Clock::serialize"
		| "catalog::clock::Clock::deserialize"
		| "catalog::clock::Clock::new"
		| "catalog::clock::deserialize_wall"
		| "catalog::clock::default_timescale"
		| "catalog::deserialize_timescale_or_default" => "clock",
		"catalog::timeline::serialize_interval"
		| "catalog::timeline::deserialize_interval"
		| "catalog::clock::MAX_SAFE_INTEGER"
		| "catalog::millis::absent" => "numbers",
		n if (n.starts_with("snapshot::") || n.starts_with("catalog::millis::")) && n.ends_with("_as") => "numbers",
		"catalog::hex::Hex::serialize_as" | "catalog::hex::Hex::deserialize_as" => "hex",
		"catalog::container::Container::serialize" | "catalog::container::Container::deserialize" => "container",
		"catalog::video::projection::Projection::serialize"
		| "catalog::video::projection::Projection::deserialize"
		| "catalog::video::projection::Projection::check" => "projection",
		"catalog::ext::Extra::deserialize" | "catalog::ext::reserved" | "catalog::ext::Extra::set" => "extra",
		"health::deserialize_path" => "observer",
		"catalog::codec_number"
		| "catalog::audio::codec::AudioCodec"
		| "catalog::video::codec::VideoCodec"
		| "catalog::mode::Mode"
		| "catalog::text::format::TextFormat"
		| "catalog::text::format::TextRole"
		| "catalog::video::stereo::Stereo"
		| "catalog::audio::layout::AudioLayout"
		| "catalog::audio::codec::AudioCodec::serialize"
		| "catalog::audio::codec::AudioCodec::deserialize"
		| "catalog::video::codec::VideoCodec::serialize"
		| "catalog::video::codec::VideoCodec::deserialize" => "strings",
		n if n.starts_with("catalog::")
			&& n != "catalog::root::Catalog::from_str"
			&& (n.ends_with("::from_str")
				|| n.ends_with("::fmt")
				|| n.starts_with("catalog::video::av1::AV1::")
				|| n.starts_with("catalog::video::vp9::VP9::")) =>
		{
			"strings"
		}
		_ => return None,
	})
}
pub fn expected(key: &str) -> &'static str {
	match key {
		"catalog" => "sha256=737624fd3aaf70ec570c48710308a3b94c333c6a42db505ba536b1583c43bb82",
		"clock" => "sha256=aa48f42a9b751ddf894b0e1f20a6274f7072d50d4bf62fb183474f0f99ab191b",
		"container" => "sha256=f2bfe8cbfbcea244eb28ba082121692b93d2bbf1c5bf086ea02fd9856b2171e3",
		"entries" => "sha256=83b24ce322b73e4b13ae6e0abeb3863cc719842a576a7c4b99c0ef5f1648f59c",
		"extra" => "sha256=9bd855d01c9763ccf3c07e7468bd9ea2d94c0b68a5845172f501f7b200f6249c",
		"fields" => "sha256=368de6c8cbb687f4de02b2b127b3bc627781ff9809115fbb3fe493791c33e5c7",
		"hex" => "sha256=dd46dc1f71145ef8120c364a9dd4b7615c06711014b360ee9456da736a39fc4e",
		"identity" => "sha256=d4b7c9ea517e6e2e3f1ab6a443059aaced17a1c96b6ad80b41c4e996367e7019",
		"msf" => "sha256=567ab5a5f32791b2d208650d88902c71f16525aaf1652dc27e65676c814ea96a",
		"numbers" => "sha256=6cf40b310b35d81408aa3cc70b24264508b89d5b8c7ce9bbcdea6abb3fe2493b",
		"observer" => "sha256=a63db8afdbe3c08161d6f62f602ad2e75cb5073bf8f08b36f7a3660e393a04c0",
		"paths" => "sha256=3d1d5efb8a9a6386ee8b7630e2a4b3ec660c32aae92b5498588bc328373a0cf3",
		"projection" => "sha256=aa7fba630ce0f16319f8135d2abc6a43c20fdd6cb68328bd265e429665bbdcf4",
		"strings" => "sha256=dbfc3ea834d8f6033f82f6bab796b1866502cfd3a3288c98510c5706f6ac7251",
		_ => unreachable!(),
	}
}

pub fn manual(
	tcx: TyCtxt<'_>,
	verified: &Verified,
	name: &str,
	direction: Direction,
	deps: &mut BTreeMap<String, Dependency>,
	site: String,
) -> Option<Definition> {
	let mut reference = |key: &str| {
		deps.insert(
			key.into(),
			Dependency {
				site: site.clone(),
				origin: Origin::Local,
			},
		);
		Shape::Reference(key.into(), vec![])
	};
	let input = direction == Direction::Input;
	let shape = match name {
		"kixel_net::path::Path" if !input && verified.0.contains("paths") => scalar("kixel-path"),
		"kixel_net::path::Relative" if verified.0.contains("paths") => scalar(if input {
			"kixel-relative"
		} else {
			"kixel-normalized-relative"
		}),
		"hang::catalog::audio::codec::AudioCodec" if verified.0.contains("strings") => {
			scalar(if input { "hang-audio-codec" } else { "string" })
		}
		"hang::catalog::video::codec::VideoCodec" if verified.0.contains("strings") => {
			scalar(if input { "hang-video-codec" } else { "string" })
		}
		"hang::catalog::clock::Clock" if verified.0.contains("clock") && verified.0.contains("numbers") => {
			let wire = reference("hang::catalog::clock::Wire");
			if input {
				Shape::TryFrom(Box::new(wire))
			} else {
				checked("hang-clock", wire)
			}
		}
		"hang::catalog::ext::Extra" if input && verified.0.contains("extra") && verified.0.contains("catalog") => {
			let msf = tcx
				.crates(())
				.iter()
				.find(|&&k| tcx.crate_name(k).as_str() == "moq_msf")?;
			deps.insert(
				"msf".into(),
				Dependency {
					site,
					origin: Origin::Contract(tcx.stable_crate_id(*msf).as_u64()),
				},
			);
			checked("hang-extra", json_map())
		}
		"hang::catalog::container::Container" if verified.0.contains("container") => {
			open_kind(reference("hang::catalog::container::Known"), "hang-unknown-container")
		}
		"hang::catalog::video::projection::Projection" if verified.0.contains("projection") => checked(
			"hang-projection",
			open_kind(
				reference("hang::catalog::video::projection::Known"),
				"hang-unknown-projection",
			),
		),
		_ => return None,
	};
	Some(Definition {
		shape,
		parameters: vec![],
		docs: BTreeMap::new(),
	})
}

fn json_map() -> Shape {
	Shape::Map(Box::new(scalar("string")), Box::new(scalar("serde_json::value::Value")))
}

// The unknown-kind branch must never rescue a malformed known variant.
fn open_kind(known: Shape, unknown: &str) -> Shape {
	Shape::Union([object::only(known), checked(unknown, json_map())].into())
}

pub fn adapter(tcx: TyCtxt<'_>, id: DefId, v: &Verified, resolved: &str, input: bool) -> Option<Adapter> {
	let verified = |key: &str| v.0.contains(key);
	let ty = tcx.type_of(id).instantiate_identity().skip_norm_wip();
	let nullable = |value| Shape::Nullable(Box::new(value));
	let safe = || scalar("hang-safe-integer");
	let positive = || scalar("hang-positive-safe-integer");
	let actual = |ty: ty::Ty<'_>| Some(path(tcx, ty.ty_adt_def()?.did()));
	let inner = || {
		let ty::Adt(adt, args) = ty.kind() else { return None };
		(path(tcx, adt.did()) == "core::option::Option").then(|| args.type_at(0))
	};
	let millis = |ty| {
		matches!(
			actual(ty).as_deref(),
			Some("core::time::Duration" | "moq_net::model::time::Timestamp")
		)
	};
	let display = |ty| {
		Some(match actual(ty)?.as_str() {
			"hang::catalog::audio::codec::AudioCodec" | "hang::catalog::video::codec::VideoCodec" => Adapter::Identity,
			"hang::catalog::text::format::TextFormat"
			| "hang::catalog::text::format::TextRole"
			| "hang::catalog::mode::Mode" => Adapter::Shape(scalar("string")),
			_ => return None,
		})
	};
	Some(match resolved {
		"hang::catalog::deserialize_object" if verified("fields") => Adapter::Object,
		"hang::catalog::deserialize_some" if verified("fields") => Adapter::OptionalObject,
		"hang::catalog::deserialize_entries" | "hang::catalog::serialize_entries"
			if verified("entries") && verified("catalog") && verified("fields") =>
		{
			Adapter::Entries
		}
		"hang::catalog::root::serialize_ext" if verified("catalog") => Adapter::Field("hang-no-reserved-members"),
		"hang::catalog::clock::deserialize_wall" if verified("clock") && verified("numbers") => Adapter::Shape(safe()),
		"hang::catalog::deserialize_timescale_or_default" if verified("clock") => {
			Adapter::Shape(scalar("NonZero<u32>"))
		}
		"hang::catalog::timeline::deserialize_interval" if verified("numbers") => Adapter::Shape(positive()),
		"hang::catalog::timeline::serialize_interval" if verified("numbers") => Adapter::Shape(nullable(positive())),
		// MillisCeil has two impls. Only the optional writer rejects zero.
		"hang::catalog::millis::MillisCeil<>" if verified("numbers") && actual(ty)? == "core::time::Duration" => {
			Adapter::Shape(safe())
		}
		"hang::catalog::millis::MillisCeil<>" if verified("numbers") && actual(inner()?)? == "core::time::Duration" => {
			Adapter::Shape(if input { safe() } else { nullable(positive()) })
		}
		"hang::snapshot::Number<>" if verified("numbers") && ty == tcx.types.u64 => Adapter::Shape(safe()),
		"hang::snapshot::Millis<>" if verified("numbers") && millis(ty) => Adapter::Shape(safe()),
		"hang::snapshot::Wall<>" if verified("numbers") && actual(ty)? == "kio::clock::wall::Wall" => {
			Adapter::Shape(scalar("hang-wall-millis"))
		}
		"core::option::Option<hang::snapshot::Number>" if verified("numbers") && inner()? == tcx.types.u64 => {
			Adapter::Shape(nullable(safe()))
		}
		"core::option::Option<hang::snapshot::Millis>" if verified("numbers") && millis(inner()?) => {
			Adapter::Shape(nullable(safe()))
		}
		"hang::health::deserialize_path" if verified("observer") && actual(ty)? == "kixel_net::path::Path" => {
			Adapter::Contract("paths", ty.ty_adt_def()?.did(), scalar("kixel-path"))
		}
		"core::option::Option<serde_with::DisplayFromStr>" if actual(inner()?)? == "kixel_net::identity::Identity" => {
			Adapter::Contract(
				"identity",
				inner()?.ty_adt_def()?.did(),
				nullable(scalar("kixel-identity")),
			)
		}
		"serde_with::DisplayFromStr<>" if verified("strings") => display(ty)?,
		"hang::catalog::NotNull<serde_with::Same>" if verified("fields") => {
			if input {
				Adapter::Present
			} else {
				Adapter::Identity
			}
		}
		name if verified("fields")
			&& let Some(adapter) = name
				.strip_prefix("hang::catalog::NotNull<")
				.and_then(|n| n.strip_suffix('>')) =>
		{
			let value = match adapter {
				"serde_with::DisplayFromStr"
					if verified("strings")
						&& matches!(
							actual(inner()?)?.as_str(),
							"hang::catalog::audio::layout::AudioLayout" | "hang::catalog::video::stereo::Stereo"
						) =>
				{
					scalar("string")
				}
				"hang::catalog::hex::Hex" if verified("hex") => Shape::Encoded {
					encoding: if input { "hex" } else { "hex-lower" }.into(),
					bytes: Box::new(adapters::bytes(false, None)),
				},
				"hang::catalog::millis::MillisCeil"
					if verified("numbers") && actual(inner()?)? == "core::time::Duration" =>
				{
					safe()
				}
				"hang::snapshot::Number" if verified("numbers") && inner()? == tcx.types.u64 => safe(),
				_ => return None,
			};
			Adapter::Shape(if input { value } else { nullable(value) })
		}
		_ => return None,
	})
}

fn field(value: Shape, required: bool) -> Field<Shape> {
	Field {
		value,
		required,
		aliases: BTreeSet::new(),
	}
}

pub fn catalog(shape: Shape, dir: Direction) -> Option<Shape> {
	let Shape::Flatten(mut record, ext) = shape else {
		return None;
	};
	if dir == Direction::Input {
		if record
			.fields
			.insert("version".into(), field(scalar("hang-version-0-4"), false))
			.is_some()
		{
			return None;
		}
		Some(checked("hang-strict-catalog", Shape::Flatten(record, ext)))
	} else {
		Some(Shape::Flatten(record, ext))
	}
}

// Remove version before decoding T. Future entries need only a valid
// version, and writing the current one depends on the enclosing map key.
pub fn entries(shape: Shape, input: bool) -> Option<Shape> {
	let Shape::Map(key, payload) = shape else { return None };
	let Shape::Reference(name, _) = &*payload else {
		return None;
	};
	let entry = name.strip_prefix("hang::catalog::")?;
	let record = |range, required| Record {
		layout: Layout::Object,
		deny_unknown_fields: false,
		fields: BTreeMap::from([("version".into(), field(scalar(range), required))]),
	};
	let payload = match entry {
		"audio::AudioConfig" => checked("hang-audio-entry", *payload),
		"video::VideoConfig" => checked("hang-video-entry", *payload),
		"thumbnail::ThumbnailConfig" => checked("hang-thumbnail-entry", *payload),
		"include::Include" if !input => return Some(Shape::Map(key, payload)),
		"binary::BinaryConfig" | "json::JsonConfig" if !input => checked("hang-no-entry-version", *payload),
		"text::TextConfig" | "include::Include" | "binary::BinaryConfig" | "json::JsonConfig" => *payload,
		_ => return None,
	};
	let current = Shape::Flatten(
		record(if input { "hang-version-0-4" } else { "hang-version-4" }, false),
		vec![field(payload, true)],
	);
	if input {
		let future = Shape::Record(record("hang-version-after-4", true));
		Some(Shape::Map(key, Box::new(Shape::Union([current, future].into()))))
	} else {
		Some(checked("hang-written-entries", Shape::Map(key, Box::new(current))))
	}
}
