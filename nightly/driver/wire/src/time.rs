//! The time crate switches JSON representations with a Cargo feature. Read the
//! compiled artifact's features, including those unified from other dependencies.
use crate::Definition;
use rust2_wire::{Direction, Shape};
use serde::Deserialize;
use std::{collections::BTreeMap, io::BufRead, path::PathBuf};

#[derive(Deserialize)]
struct Artifact {
	target: Target,
	features: Vec<String>,
	filenames: Vec<PathBuf>,
}
#[derive(Deserialize)]
struct Target {
	name: String,
}

pub fn features(stdout: impl BufRead) -> std::io::Result<BTreeMap<PathBuf, bool>> {
	let mut modes = BTreeMap::new();
	for line in stdout.lines() {
		let line = line?;
		if let Ok(artifact) = serde_json::from_str::<Artifact>(&line)
			&& artifact.target.name == "time"
			&& artifact.features.iter().any(|f| f == "serde")
		{
			let human = artifact.features.iter().any(|f| f == "serde-human-readable");
			for file in artifact.filenames {
				modes.insert(file.canonicalize()?, human);
			}
		}
	}
	Ok(modes)
}

pub fn definition(name: &str, human: bool, direction: Direction) -> Option<Definition> {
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
	let tuple = Shape::Tuple {
		items: components.iter().map(|t| Shape::Scalar((*t).into())).collect(),
		// The offset visitor defaults omitted minutes and seconds to zero.
		required: if direction == Direction::Input && name == "time::utc_offset::UtcOffset" {
			1
		} else {
			components.len()
		},
	};
	let shape = match (human, direction) {
		(false, _) => tuple,
		(true, Direction::Output) => Shape::Scalar(name.into()),
		(true, Direction::Input) => Shape::Union([tuple, Shape::Scalar(name.into())].into()),
	};
	Some(Definition {
		parameters: vec![],
		docs: Default::default(),
		shape,
	})
}
