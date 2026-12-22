use super::*;
use serde_json::json;

/// An export of these records and functions, named as given.
fn export(records: Value, functions: Value, names: Value) -> Value {
	json!({
		"api": {
			"targets": ["x86_64-unknown-linux-gnu"], "records": records, "enums": [], "objects": [], "callbacks": [],
			"functions": functions, "constants": [],
		},
		"names": names,
	})
}

fn log(old: &Value, new: &Value) -> String {
	let text = changelog(Some(old), new, "0.4.11").unwrap();
	text.strip_prefix("## API changes since 0.4.11\n").unwrap().into()
}

#[test]
fn proofs_are_no_api_change() {
	let track = |size: u64, proven: bool| {
		let mut track = json!({
			"path": ["moq", "Track"],
			"on": 1,
			"traits": {"eq": true},
			"opaque": {"size": size, "align": 8, "dense": proven},
			"methods": [{"path": ["moq", "Track", "seq"], "access": {"Field": {"set": false, "through": true}}}],
		});
		if proven {
			track["trivial_drop"] = true.into();
			track["traits"] = json!({"eq": true, "leaf_eq": true, "leaf_hash": true, "leaf_sized": true});
			track["sizes"] = json!({"x86_64-unknown-linux-gnu": size});
			track["methods"][0]["leaf"] = true.into();
			track["methods"][0]["no_foreign_callback"] = true.into();
			let access = json!({"set": false, "through": true, "read": "Copy", "unfrozen": true, "copy": true});
			track["methods"][0]["access"]["Field"] = access;
		}
		export(json!([track]), json!([]), json!({}))
	};
	assert_eq!(log(&track(16, false), &track(16, true)), "\nNone.\n");
	// A word-sized opaque value's public binding type depends on it being dense.
	assert_eq!(
		log(&track(8, false), &track(8, true)),
		"\n### Changed\n\n- struct `moq::Track`\n"
	);
	// The opaque layout and the field's access are public.
	let mut new = track(24, true);
	new["api"]["records"][0]["methods"][0]["access"]["Field"]["through"] = false.into();
	assert_eq!(
		log(&track(16, false), &new),
		"\n### Changed\n\n- get `moq::Track::seq`\n- struct `moq::Track`\n"
	);
}

#[test]
fn an_exception_class_is_renamed_once() {
	let kotlin = |names: Value| export(json!([]), json!([]), json!({"Kotlin": names}));
	let class = "- Kotlin exception class for `vec_u16` from `ArrayError` to `WordArrayError`\n";
	let native = "- Kotlin exception class for `vec_u16` / as `UShortArray` from `ArrayError` to `WordArrayError`\n";
	let old = kotlin(json!({"error vec_u16": "ArrayError", "error vec_u16 / as UShortArray": "ArrayError"}));
	let new = kotlin(json!({"error vec_u16": "WordArrayError", "error vec_u16 / as UShortArray": "WordArrayError"}));
	assert_eq!(log(&old, &new), format!("\n### Renamed\n\n{native}"));
	// A native type can be respelled even as its exception class changes.
	let respelled =
		kotlin(json!({"error vec_u16": "WordArrayError", "error vec_u16 / as List<UShort>": "WordArrayError"}));
	assert_eq!(log(&old, &respelled), format!("\n### Renamed\n\n{class}"));
	let unaliased = kotlin(json!({"error vec_u16": "ArrayError"}));
	assert_eq!(log(&unaliased, &respelled), format!("\n### Renamed\n\n{class}"));
	// The class keeps its name for one native type, and another's class is new.
	let kept = kotlin(json!({"error vec_u16": "WordArrayError", "error vec_u16 / as List<UShort>": "ArrayError"}));
	assert_eq!(log(&unaliased, &kept), "\nNone.\n");
}

#[test]
fn an_overload_is_named_by_what_it_omits() {
	let swift = |all: &str, some: &str| {
		let names = json!({"Swift": {"fn moq::open / omitted ": all, "fn moq::open / omitted 0,2": some}});
		export(json!([]), json!([]), names)
	};
	assert_eq!(
		log(&swift("open", "open"), &swift("openTrack", "`open`")),
		"\n### Renamed\n\n\
		 - Swift fn `moq::open` / overload omitting Rust parameter indices 0,2 (zero-based) from `open` to `` `open` ``\n\
		 - Swift fn `moq::open` / overload with all Rust parameters from `open` to `openTrack`\n"
	);
}

#[test]
fn a_made_object_is_named_not_indexed() {
	let task = |index: u64, objects: Value| {
		let made = json!({"at": 0, "kind": {"Made": {"object": index, "make": "new"}}});
		let mut export = export(json!([]), json!([{"path": ["moq", "poll"], "task": made}]), json!({}));
		export["api"]["objects"] = objects;
		export
	};
	let (clock, waiter) = (json!({"path": ["moq", "Clock"]}), json!({"path": ["moq", "Waiter"]}));
	let old = task(0, json!([waiter]));
	assert_eq!(
		log(&old, &task(1, json!([clock, waiter]))),
		"\n### Added\n\n- type `moq::Clock`\n"
	);
	assert_eq!(
		log(&old, &task(0, json!([clock, waiter]))),
		"\n### Changed\n\n- fn `moq::poll`\n\n### Added\n\n- type `moq::Clock`\n"
	);
}

#[test]
fn refuses_an_export_it_cannot_read() {
	let whole = export(json!([]), json!([]), json!({}));
	let refused = |new: &Value| changelog(Some(&whole), new, "0.4.11").unwrap_err().to_string();
	let mut lacking = whole.clone();
	lacking["api"].as_object_mut().unwrap().remove("enums");
	assert_eq!(refused(&lacking), "api.json holds no enums");
	let dangling = export(
		json!([]),
		json!([{"path": ["moq", "open"], "ok": {"Record": 0}}]),
		json!({}),
	);
	assert_eq!(refused(&dangling), "the api names records 0, which it lacks");
	let nameless = export(json!([{"on": 1}]), json!([]), json!({}));
	assert_eq!(refused(&nameless), "an api item has no path");
}
