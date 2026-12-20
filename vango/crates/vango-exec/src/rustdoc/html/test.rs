use serde_json::json;

use super::*;

fn part(names: &[&str], paths: Value, entries: Value) -> Value {
	json!({"version": "V2", "search_index": {"names": names, "path_data": paths, "entry_data": entries}})
}

/// The trait-parent column of each row, as stored.
fn trait_parents(part: &Value) -> Vec<Value> {
	part["search_index"]["entry_data"]
		.as_array()
		.unwrap()
		.iter()
		.map(|entry| entry.get(5).cloned().unwrap_or(Value::Null))
		.collect()
}

#[test]
fn maps_trait_parents_into_combined_rows() {
	// Both crates name core::convert::From, at row 1 in alpha and row 2 in beta. Stored IDs are row + 1.
	let alpha = part(
		&["alpha", "From", "from"],
		json!([null, [10, "core::convert"], null]),
		json!([null, null, [0, 13, 0, 0, 0, 2, 0, 0]]),
	);
	let beta = part(
		&["beta", "Beta", "From", "from"],
		json!([null, [3, "beta"], [10, "core::convert"], null]),
		json!([null, null, null, [0, 13, 0, 0, 2, 3, 0, 0, "x"]]),
	);
	// Gamma's own trait is new to the combined index, so it lands at gamma's offset, 3 + 4.
	let gamma = part(
		&["gamma", "Tr", "f"],
		json!([null, [8, "gamma"], null]),
		json!([null, null, [0, 13, 0, 0, 0, 2, 0, 0]]),
	);
	let mut parts = [alpha, beta, gamma];
	repair(&mut parts).unwrap();
	assert_eq!(trait_parents(&parts[0]), [Value::Null, Value::Null, json!(2)]);
	// Beta's From joins alpha's row 1 rather than its own row 3 + 2.
	assert_eq!(
		trait_parents(&parts[1]),
		[Value::Null, Value::Null, Value::Null, json!(2)]
	);
	assert_eq!(
		trait_parents(&parts[2]),
		[Value::Null, Value::Null, json!(3 + 4 + 1 + 1)]
	);
	// The union already remaps every other ID column, so those stay local.
	assert_eq!(parts[1]["search_index"]["entry_data"][3][4], 2);
}

#[test]
fn refuses_unrecognized_parts() {
	let valid = || {
		part(
			&["alpha", "From", "from"],
			json!([null, [10, "core::convert"], null]),
			json!([null, null, [0, 13, 0, 0, 0, 2, 0, 0]]),
		)
	};
	assert!(repair(&mut [valid()]).is_some());
	let mut newer = valid();
	newer["version"] = json!("V3");
	// A trait parent naming a row without a path, a negative ID, an extra column, or a short column.
	let mut pathless = valid();
	pathless["search_index"]["entry_data"][2][5] = json!(1);
	let mut negative = valid();
	negative["search_index"]["entry_data"][2][5] = json!(-1);
	let mut wide = valid();
	wide["search_index"]["path_data"][1] = json!([10, "core::convert", "", 0]);
	let mut short = valid();
	short["search_index"]["entry_data"] = json!([null, null]);
	for part in [newer, pathless, negative, wide, short] {
		assert!(repair(&mut [part.clone()]).is_none(), "{part}");
	}
}

#[test]
fn orders_dependencies_before_consumers_or_refuses_cycles() {
	let reference = |module: &str| part(&["Item"], json!([[3, module]]), json!([null]));
	let app = reference("util::inner");
	let util = reference("util");
	let other = reference("core");
	let parts = BTreeMap::from([("app", app.clone()), ("util", util), ("other", other)]);
	let ordered = order(parts).unwrap();
	assert_eq!(
		ordered.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
		["other", "util", "app"]
	);
	assert!(order(BTreeMap::from([("app", app), ("util", reference("app"))])).is_none());
}

#[test]
fn accepts_duplicate_paths_for_rustdoc_union() {
	let paths = json!([[3, "shared"]]);
	let reference = part(&["Item"], paths.clone(), json!([null]));
	let item = part(&["Item"], paths, json!([[0, 3, 0, 0, 0, 0, 0, 0]]));
	assert!(repair(&mut [reference, item]).is_some());
}
