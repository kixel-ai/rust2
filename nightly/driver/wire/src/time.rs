//! The time crate switches JSON representations with a Cargo feature. Read the
//! compiled artifact's features, including those unified from other dependencies.
use crate::{Definition, Entry};
use rust2_wire::Shape;
use serde::Deserialize;
use std::{collections::BTreeSet, io::BufRead};

#[derive(Deserialize)]
struct Artifact {
	target: Target,
	features: Vec<String>,
}
#[derive(Deserialize)]
struct Target {
	name: String,
}

pub fn features(stdout: impl BufRead) -> std::io::Result<BTreeSet<bool>> {
	let mut modes = BTreeSet::new();
	for line in stdout.lines() {
		let line = line?;
		if let Ok(artifact) = serde_json::from_str::<Artifact>(&line)
			&& artifact.target.name == "time"
			&& artifact.features.iter().any(|f| f == "serde")
		{
			modes.insert(artifact.features.iter().any(|f| f == "serde-human-readable"));
		}
	}
	Ok(modes)
}

pub fn definition(name: &str, site: &str, modes: &BTreeSet<bool>) -> Option<Entry> {
	let components: &[&str] = match name {
		"time::date::Date" => &["i32", "u16"],
		"time::offset_date_time::OffsetDateTime" => &["i32", "u16", "u8", "u8", "u8", "u32", "i8", "i8", "i8"],
		"time::plain_date_time::PlainDateTime"
		| "time::primitive_date_time::PrimitiveDateTime"
		| "time::utc_date_time::UtcDateTime" => &["i32", "u16", "u8", "u8", "u8", "u32"],
		"time::time::Time" => &["u8", "u8", "u8", "u32"],
		"time::utc_offset::UtcOffset" => &["i8", "i8", "i8"],
		"time::duration::Duration" | "time::signed_duration::SignedDuration" => &["i64", "i32"],
		_ => return None,
	};
	if modes.len() != 1 {
		return None;
	}
	let shape = if modes.contains(&true) {
		Shape::Scalar(name.into())
	} else {
		Shape::Tuple {
			items: components.iter().map(|t| Shape::Scalar((*t).into())).collect(),
			required: components.len(),
		}
	};
	Some(Entry {
		site: site.into(),
		dependencies: Default::default(),
		schema: Ok(Definition {
			parameters: vec![],
			docs: Default::default(),
			shape,
		}),
	})
}
