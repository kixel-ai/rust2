#[expect(
	dead_code,
	reason = "the compiler fixture contains additional router roots and an unrelated codec"
)]
#[path = "data/http.rs"]
mod fixture;
use axum::{
	body::{Body, to_bytes},
	http::Request,
};
use serde_json::{Value, json};
use std::{fs, process::Command};
use tower::ServiceExt;

#[tokio::test]
async fn router_contract() {
	let dir = tempfile::tempdir().unwrap();
	let root = dir.path();
	fs::create_dir(root.join("src")).unwrap();
	fs::write(
		root.join("Cargo.toml"),
		r#"[package]
name="fixture"
edition="2024"
version="0.0.0"
[workspace]
[dependencies]
serde={version="1",features=["derive"]}
serde_json="1"
axum={version="0.8",default-features=false,features=["json","query"]}
"#,
	)
	.unwrap();
	let source = include_str!("data/http.rs");
	let src = root.join("src/lib.rs");
	fs::write(&src, source).unwrap();
	let run = |action: &str, router: &str, ok: bool| {
		let out = Command::new(env!("CARGO_BIN_EXE_rust2-wire"))
			.current_dir(root)
			.env(
				"CARGO_TARGET_DIR",
				std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("wire-http"),
			)
			.args([
				action,
				"--router",
				router,
				"--webhooks",
				if router == "fixture::updates" {
					"fixture::outgoing"
				} else {
					"fixture::deliveries"
				},
				"--",
				"--offline",
			])
			.output()
			.unwrap();
		let err = String::from_utf8(out.stderr).unwrap();
		assert_eq!(out.status.success(), ok, "{err}");
		if ok {
			String::from_utf8(out.stdout).unwrap()
		} else {
			err
		}
	};
	let routes = "fixture::routes";
	run("lock", routes, true);
	let lock = fs::read_to_string(root.join("wire.json")).unwrap();
	assert!(!lock.contains("Private"));
	run("check", routes, true);
	let generated = run("openapi", routes, true);
	assert_eq!(generated, run("openapi", routes, true));
	let doc: Value = serde_json::from_str(&generated).unwrap();
	let op = &doc["paths"]["/v1/items/{id}"]["post"];
	assert_eq!(op["operationId"], "createItem");
	assert_eq!(op["summary"], "Create an item.");
	assert_eq!(op["description"], "Returns the stored count.");
	assert_eq!(doc["paths"]["/v1/demo/ping"]["get"]["operationId"], "ping");
	assert_eq!(doc["openapi"], "3.1.0");
	assert_eq!(op["parameters"][0]["name"], "id");
	assert_eq!(op["parameters"][0]["required"], true);
	assert_eq!(op["parameters"][1]["name"], "verbose");
	assert_eq!(op["parameters"][1]["required"], false);
	let webhook = &doc["webhooks"]["item.created"]["post"];
	assert_eq!(
		webhook["requestBody"]["content"]["application/json"]["schema"]["$ref"],
		"#/components/schemas/fixture.Notice.Output"
	);
	assert_eq!(
		webhook["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
		"#/components/schemas/fixture.Ack.Input"
	);
	let table = fixture::routes();
	assert_eq!(table.registry.len(), doc["paths"].as_object().unwrap().len());
	let mut published = doc.clone();
	published["paths"]
		.as_object_mut()
		.unwrap()
		.retain(|p, _| !p.starts_with("/v1/demo/"));
	assert_eq!(published["paths"].as_object().unwrap().len(), 1);
	for (id, body, status) in [
		(1, json!({"count":3}), 201),
		(2, json!([4]), 201),
		(1, json!({"count":0}), 400),
		(0, json!([2]), 503),
		(1, json!([256]), 422),
		(1, json!({"count":-1}), 422),
		(1, json!({"count":1,"extra":false}), 422),
		(1, json!([]), 422),
		(1, json!({}), 422),
	] {
		let request = &op["requestBody"]["content"]["application/json"]["schema"];
		assert_eq!(accepts(&doc, request, &body), status != 422, "{body}");
		let req = Request::post(format!("/v1/items/{id}?verbose=true"))
			.header("content-type", "application/json")
			.body(Body::from(body.to_string()))
			.unwrap();
		let response = table.dashboard.clone().oneshot(req).await.unwrap();
		assert_eq!(response.status(), status);
		if status != 422 {
			let value: Value =
				serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
			let schema = &op["responses"][status.to_string()]["content"]["application/json"]["schema"];
			assert!(accepts(&doc, schema, &value), "{status} {value}");
			assert!(!accepts(&doc, schema, &json!({})));
		}
	}
	let nested: Value = serde_json::from_str(&run("openapi", "fixture::nested", true)).unwrap();
	assert_eq!(nested["paths"]["/v1/ping"]["get"]["operationId"], "ping");
	assert!(nested["paths"]["/ready"]["get"]["responses"]["204"].is_object());
	assert_eq!(
		nested["paths"]["/ready"]["post"]["responses"]["200"]["content"]["text/vtt; charset=utf-8"]["schema"]["type"],
		"string"
	);
	assert_eq!(nested["paths"]["/ready"]["put"]["parameters"][0]["name"], "x-token");
	let updates: Value = serde_json::from_str(&run("openapi", "fixture::updates", true)).unwrap();
	let path = "/orgs/{org}/items/{id}";
	let update = &updates["paths"][path]["post"];
	assert!(update["responses"]["202"].is_object());
	assert_eq!(updates["paths"][path]["get"]["parameters"][0]["name"], "org");
	assert_eq!(
		updates["paths"][path]["get"]["parameters"][1]["schema"]["maximum"],
		u32::MAX
	);
	let delivered = &updates["webhooks"]["item.published"]["post"];
	let schema = &delivered["requestBody"]["content"]["application/json"]["schema"];
	assert!(accepts(&updates, schema, &fixture::sample()));
	assert!(!accepts(&updates, schema, &json!({"scope":"all"})));
	assert!(!accepts(&updates, schema, &json!({"count":4,"scope":"unknown"})));
	assert_eq!(
		delivered["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
		"#/components/schemas/fixture.Accepted.Input"
	);
	for (input, status) in [
		(json!({"kind":"notify","scope":"all"}), 202),
		(json!({"kind":"notify","scope":["example"]}), 202),
		(json!({"kind":"notify","scope":"none"}), 422),
		(json!({"kind":"other","scope":"all"}), 422),
		(json!({"kind":"notify","scope":"all","other":true}), 422),
		(json!(["notify", "all"]), 202),
	] {
		let response = fixture::updates()
			.oneshot(
				Request::post("/orgs/demo/items/4")
					.header("content-type", "application/json")
					.body(Body::from(input.to_string()))
					.unwrap(),
			)
			.await
			.unwrap();
		assert_eq!(response.status(), status, "{input}");
		assert_eq!(
			accepts(
				&updates,
				&update["requestBody"]["content"]["application/json"]["schema"],
				&input
			),
			status == 202,
			"{input}"
		);
	}
	for (from, to, reason) in [
		("verbose: Option<bool>", "verbose: Option<bool>, limit: u32", "limit"),
		("dashboard POST", "dashboard PUT", "removed"),
		("items/{id}", "things/{id}", "removed"),
		("verbose: bool", "#[serde(rename=\"details\")] verbose: bool", "verbose"),
		(
			"message: String",
			"#[serde(rename=\"reason\")] message: String",
			"Failure",
		),
		(
			"struct Notice {",
			"struct Notice { #[serde(rename=\"amount\")]",
			"Output",
		),
		("accepted: bool", "accepted: bool, required: bool", "Input"),
	] {
		assert!(source.contains(from), "{from}");
		let mut changed = source.replace(from, to);
		if from == "accepted: bool" {
			changed = changed.replace("accepted: true", "accepted: true, required: true");
		}
		fs::write(&src, changed).unwrap();
		let err = run("check", routes, false);
		assert!(
			err.contains("rust2-wire:") && err.contains(reason) && !err.contains("cargo check failed"),
			"{err}"
		);
	}
	for (from, to, reason) in [
		(
			"parts.extensions.get::<Self>()",
			r#"parts.headers.get("x-identity")"#,
			"opaque or repeated extractor",
		),
		("Json<Published>", "Json<Private>", "opaque manual Output codec"),
		(
			"Ok(StatusCode::ACCEPTED)",
			"Ok(StatusCode::from_u16(202).unwrap())",
			"constant HTTP status",
		),
	] {
		assert!(source.contains(from));
		fs::write(&src, source.replace(from, to)).unwrap();
		let err = run("lock", "fixture::updates", false);
		assert!(
			err.contains("src/lib.rs:") && err.contains(reason) && !err.contains("cargo check failed"),
			"{err}"
		);
		assert_eq!(lock, fs::read_to_string(root.join("wire.json")).unwrap());
	}
	for (from, to, reason) in [
		(
			"async fn ready() -> StatusCode {\n\tStatusCode::NO_CONTENT",
			"async fn ready() -> Response { let stored = StatusCode::ACCEPTED.into_response(); stored",
			"opaque response",
		),
		(
			"async fn ping()",
			"async fn ping(_: axum::http::HeaderMap)",
			"opaque HeaderMap",
		),
		("route(\"/ping\",", "route(&format!(\"/{}\", 1),", "literal"),
		(
			"let Json(value) =",
			"let _original = &req; let Json(value) =",
			"opaque or repeated extractor",
		),
		(
			"axum::Json(self.0).into_response()",
			"StatusCode::OK.into_response()",
			"opaque response",
		),
		(
			"StatusCode::NO_CONTENT",
			"StatusCode::from_u16(204).unwrap()",
			"constant HTTP status",
		),
		(
			"get(\"x-token\")",
			"get(format!(\"x-{}\", 1))",
			"opaque or repeated extractor",
		),
	] {
		assert!(source.contains(from), "{from}");
		fs::write(&src, source.replace(from, to)).unwrap();
		let err = run("lock", "fixture::nested", false);
		assert!(
			err.contains("src/lib.rs:") && err.contains(reason) && !err.contains("cargo check failed"),
			"{err}"
		);
		assert_eq!(lock, fs::read_to_string(root.join("wire.json")).unwrap());
	}
}

// Independent interpreter for the JSON Schema keywords the native fixture exercises.
fn accepts(doc: &Value, schema: &Value, value: &Value) -> bool {
	if let Some(reference) = schema["$ref"].as_str() {
		return accepts(doc, doc.pointer(reference.strip_prefix('#').unwrap()).unwrap(), value);
	}
	if let Some(cases) = schema["anyOf"].as_array() {
		return cases.iter().any(|s| accepts(doc, s, value));
	}
	if let Some(tag) = schema.get("const") {
		return tag == value;
	}
	if let Some(values) = schema["enum"].as_array() {
		return values.contains(value);
	}
	match schema["type"].as_str().unwrap() {
		"object" => value.as_object().is_some_and(|map| {
			schema["required"]
				.as_array()
				.into_iter()
				.flatten()
				.all(|key| map.contains_key(key.as_str().unwrap()))
				&& map.iter().all(|(key, v)| {
					schema["properties"]
						.get(key)
						.map_or(schema["additionalProperties"] != false, |s| accepts(doc, s, v))
				})
		}),
		"array" => value.as_array().is_some_and(|items| {
			(schema["minItems"].as_u64().unwrap_or(0)..=schema["maxItems"].as_u64().unwrap_or(u64::MAX))
				.contains(&(items.len() as u64))
				&& items
					.iter()
					.enumerate()
					.all(|(i, v)| accepts(doc, schema.get("items").unwrap_or(&schema["prefixItems"][i]), v))
		}),
		"integer" => value
			.as_i64()
			.is_some_and(|v| (schema["minimum"].as_i64().unwrap()..=schema["maximum"].as_i64().unwrap()).contains(&v)),
		"string" => value.is_string(),
		"boolean" => value.is_boolean(),
		other => panic!("unverified keyword {other}"),
	}
}
