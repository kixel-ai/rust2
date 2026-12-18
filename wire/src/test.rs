use super::*;

#[derive(Serialize, Deserialize)]
struct Required {
	value: u64,
}

#[derive(Serialize, Deserialize)]
struct Optional {
	#[serde(default, skip_serializing_if = "is_zero")]
	value: u64,
}

fn is_zero(value: &u64) -> bool {
	*value == 0
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Strict {}

#[derive(Deserialize)]
struct Open {}

fn record(required: bool) -> Record<Shape> {
	Record {
		layout: Layout::Object,
		fields: BTreeMap::from([(
			"value".into(),
			Field {
				value: Shape::Scalar("u64".into()),
				required,
				aliases: BTreeSet::new(),
			},
		)]),
		deny_unknown_fields: false,
	}
}

#[test]
fn missing_keys_reverse_direction() {
	let absent = serde_json::to_value(Optional { value: 0 }).unwrap();
	let present = serde_json::to_value(Required { value: 12 }).unwrap();
	let optional = record(false);
	let required = record(true);
	assert_eq!(
		optional.changes(&required, Direction::Input).is_empty(),
		serde_json::from_value::<Required>(absent.clone()).is_ok()
	);
	assert_eq!(
		optional.changes(&required, Direction::Output).is_empty(),
		serde_json::from_value::<Optional>(present.clone()).is_ok()
	);
	assert_eq!(
		required.changes(&optional, Direction::Input).is_empty(),
		serde_json::from_value::<Optional>(present).is_ok()
	);
	assert_eq!(
		required.changes(&optional, Direction::Output).is_empty(),
		serde_json::from_value::<Required>(absent).is_ok()
	);
}

#[test]
fn additions_obey_the_old_reader() {
	let mut old = record(false);
	old.fields.clear();
	let new = record(true);
	let payload = serde_json::to_value(Required { value: 5 }).unwrap();
	assert_eq!(
		old.changes(&new, Direction::Output).is_empty(),
		serde_json::from_value::<Open>(payload.clone()).is_ok()
	);
	old.deny_unknown_fields = true;
	assert_eq!(
		old.changes(&new, Direction::Output).is_empty(),
		serde_json::from_value::<Strict>(payload).is_ok()
	);
	assert_eq!(old.changes(&new, Direction::Input), [Break::Added("value")]);
	assert!(old.changes(&record(false), Direction::Input).is_empty());
	assert_eq!(new.changes(&old, Direction::Output), [Break::Removed("value")]);
}

#[test]
fn tagged_additions_need_an_old_catch_all_only_on_output() {
	#[derive(Serialize, Deserialize)]
	#[serde(tag = "kind")]
	enum Old {
		A,
	}
	#[derive(Serialize, Deserialize)]
	#[serde(tag = "kind")]
	enum New {
		A,
		B,
	}
	#[derive(Deserialize)]
	#[serde(tag = "kind")]
	enum Open {
		A,
		#[serde(other)]
		Other,
	}
	let mut old = Tagged {
		variants: BTreeMap::from([("A".into(), Shape::Unit)]),
		other: None,
	};
	let new = Tagged {
		variants: BTreeMap::from([("A".into(), Shape::Unit), ("B".into(), Shape::Unit)]),
		other: None,
	};
	let tag = Tag::Internal("kind".into());
	let payload = serde_json::to_value(New::B).unwrap();
	assert_eq!(
		old.changes(&new, Direction::Output, &tag).is_empty(),
		serde_json::from_value::<Old>(payload.clone()).is_ok()
	);
	assert_eq!(
		old.changes(&new, Direction::Input, &tag).is_empty(),
		serde_json::from_value::<New>(serde_json::to_value(Old::A).unwrap()).is_ok()
	);
	old.variants.insert("Other".into(), Shape::Unit);
	old.other = Some("Other".into());
	let mut extended = new;
	extended.variants.insert("Other".into(), Shape::Unit);
	extended.other = old.other.clone();
	assert_eq!(
		old.changes(&extended, Direction::Output, &tag).is_empty(),
		serde_json::from_value::<Open>(payload).is_ok()
	);
}

#[test]
fn removing_an_input_alias_breaks_old_requests() {
	#[derive(Deserialize)]
	struct Renamed {
		#[serde(alias = "old")]
		value: u64,
	}
	let request = serde_json::json!({"old": 5});
	assert_eq!(serde_json::from_value::<Renamed>(request.clone()).unwrap().value, 5);
	assert!(serde_json::from_value::<Required>(request).is_err());
	let mut old = record(true);
	old.fields.get_mut("value").unwrap().aliases.insert("old".into());
	let new = record(true);
	assert_eq!(old.changes(&new, Direction::Input), [Break::Alias("old")]);
	assert!(old.changes(&new, Direction::Output).is_empty());
}

#[test]
fn unions_are_directional_inside_containers_but_never_reorder_trials() {
	use Shape::*;
	let text = Scalar("string".into());
	let bytes = Sequence(Box::new(Scalar("u8".into())));
	let both = Union([text.clone(), bytes.clone()].into());
	let wider = Union([text.clone(), bytes.clone(), Unit].into());
	let nested = |value| {
		let mut fields = record(true);
		let tuple = Tuple {
			items: vec![value],
			required: 1,
		};
		let map = Map(Box::new(text.clone()), Box::new(tuple));
		let list = Sequence(Box::new(Array(Box::new(map), 2)));
		fields.fields.get_mut("value").unwrap().value = Newtype(Box::new(Nullable(Box::new(list))));
		Record(fields)
	};
	for (small, large) in [(bytes.clone(), both.clone()), (both.clone(), wider)] {
		let small = nested(small);
		let large = nested(large);
		assert!(small.changes(&large, Direction::Input).is_empty());
		assert!(!large.changes(&small, Direction::Input).is_empty());
		assert!(large.changes(&small, Direction::Output).is_empty());
		assert!(!small.changes(&large, Direction::Output).is_empty());
	}
	let old = Untagged(vec![bytes.clone(), text.clone()]);
	let new = Untagged(vec![both, text]);
	assert!(!old.changes(&new, Direction::Input).is_empty());
}

#[test]
fn map_and_ignored_readers_are_directional() {
	let mut both = record(true);
	both.layout = Layout::ObjectOrArray {
		fields: vec!["value".into()],
		required: 1,
	};
	let both = Shape::Record(both);
	let object = Shape::Record(record(true));
	assert!(serde_json::from_str::<Required>("[1]").is_ok());
	assert!(!both.changes(&object, Direction::Input).is_empty());
	assert!(object.changes(&both, Direction::Input).is_empty());
	assert!(serde_json::from_str::<serde::de::IgnoredAny>("false").is_ok());
	assert!(object.changes(&Shape::Ignored, Direction::Input).is_empty());
	assert!(!Shape::Ignored.changes(&object, Direction::Input).is_empty());
	assert!(!object.changes(&Shape::Ignored, Direction::Output).is_empty());
}
