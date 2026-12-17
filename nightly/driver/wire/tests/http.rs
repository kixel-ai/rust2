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
	for (url, status) in [("/filter", 200), ("/filter?tags=a&tags=b", 400)] {
		let response = fixture::invalid_query()
			.oneshot(Request::get(url).body(Body::empty()).unwrap())
			.await
			.unwrap();
		assert_eq!(response.status(), status);
	}
	let error = run("lock", "fixture::invalid_query", false);
	assert!(error.contains("src/lib.rs:") && error.contains("tags"), "{error}");

	let transport = "fixture::transport";
	run("lock", transport, true);
	let probe_lock = fs::read_to_string(root.join("wire.json")).unwrap();
	assert!(!probe_lock.contains("Private") && !probe_lock.contains("Failure") && !probe_lock.contains("Unavailable"));
	let http: Value = serde_json::from_str(&run("openapi", transport, true)).unwrap();
	let find = &http["paths"]["/api/users/v{version}/{id}"]["get"];
	assert_eq!(find["tags"], json!(["users"]));
	assert!(
		find["parameters"]
			.as_array()
			.unwrap()
			.iter()
			.any(|p| p["name"] == "version" && p["required"] == true)
	);
	let router = fixture::transport();
	for (uri, status) in [("/page", 200), ("/strict", 400)] {
		let response = router
			.clone()
			.oneshot(Request::get(uri).body(Body::empty()).unwrap())
			.await
			.unwrap();
		assert_eq!(response.status(), status);
		assert_eq!(http["paths"][uri]["get"]["parameters"][0]["required"], status == 400);
	}
	fs::write(&src, source.replace(r#"#[serde(from = "Option<u64>")]"#, "")).unwrap();
	assert!(run("check", transport, false).contains("Presence(\"limit\")"));
	let found = router
		.clone()
		.oneshot(Request::get("/api/users/v2/7").body(Body::empty()).unwrap())
		.await
		.unwrap();
	assert_eq!(to_bytes(found.into_body(), usize::MAX).await.unwrap(), "7");
	for (id, status) in [(1, 200), (0, 503)] {
		let response = router
			.clone()
			.oneshot(Request::head(format!("/ready/{id}")).body(Body::empty()).unwrap())
			.await
			.unwrap();
		assert_eq!(response.status(), status);
		assert!(to_bytes(response.into_body(), usize::MAX).await.unwrap().is_empty());
		let case = &http["paths"]["/ready/{id}"]["head"]["responses"][status.to_string()];
		assert!(case.is_object() && case.get("content").is_none());
	}
	let echo = &http["paths"]["/echo"]["post"];
	for (body, status) in [("1e39", 200), ("2", 200), ("null", 422)] {
		let input = &echo["requestBody"]["content"]["application/json"]["schema"];
		assert_eq!(
			accepts(&http, input, &serde_json::from_str(body).unwrap()),
			status == 200
		);
		let response = router
			.clone()
			.oneshot(
				Request::post("/echo")
					.header("content-type", "application/json")
					.body(Body::from(body))
					.unwrap(),
			)
			.await
			.unwrap();
		assert_eq!(response.status(), status);
		if status == 200 {
			let output = &echo["responses"]["200"]["content"]["application/json"]["schema"];
			let value: Value =
				serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
			assert_eq!(value.is_null(), body == "1e39");
			assert!(accepts(&http, output, &value));
		}
	}
	for (width, compatible) in [("u64", true), ("u16", false)] {
		fs::write(
			&src,
			source.replace("probe(Path(id): Path<u32>", &format!("probe(Path(id): Path<{width}>")),
		)
		.unwrap();
		let result = run("check", transport, compatible);
		if !compatible {
			assert!(result.contains("path Value") && result.contains("id"), "{result}");
		}
	}
	fs::write(&src, source).unwrap();
	let routes = "fixture::routes";
	run("lock", routes, true);
	let lock = fs::read_to_string(root.join("wire.json")).unwrap();
	assert!(!lock.contains("Private"));
	assert!(!lock.contains("fixture::Search"));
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
	assert!(accepts(
		&doc,
		&webhook["requestBody"]["content"]["application/json"]["schema"],
		&json!({"count":1,"extra":true})
	));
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
			let mut extended = value;
			extended["new"] = json!(true);
			assert!(accepts(&doc, schema, &extended));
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
	let parameters = updates["paths"][path]["get"]["parameters"].as_array().unwrap();
	assert!(parameters.iter().any(|p| p["name"] == "org"));
	assert_eq!(
		parameters.iter().find(|p| p["name"] == "id").unwrap()["schema"]["maximum"],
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
	let compatible = source
		.replace("verbose: Option<bool>", "limit: Option<u32>, verbose: Option<bool>")
		.replace("async fn ping()", "async fn ping(_: Query<Search>)")
		.replace("StatusCode::SERVICE_UNAVAILABLE", "StatusCode::BAD_REQUEST")
		.replace("Json(Unavailable {", "Json(Failure {")
		.replace("verbose: bool", "verbose: bool, extra: bool")
		.replace("verbose: search.verbose", "extra: true, verbose: search.verbose");
	fs::write(&src, &compatible).unwrap();
	run("check", routes, true);
	run("lock", routes, true);
	fs::write(
		&src,
		compatible.replace(
			"limit: Option<u32>, verbose: Option<bool>",
			"verbose: Option<bool>, limit: Option<u32>",
		),
	)
	.unwrap();
	run("check", routes, true);
	// A sender may learn to accept a new acknowledgement, but not forget one.
	let more_acks = source
		.replace(
			"Json(_): Json<Notice>) -> Json<Ack> {",
			"Json(notice): Json<Notice>) -> Response { if notice.count == 0 { return StatusCode::NO_CONTENT.into_response(); }",
		)
		.replace(
			"Json(Ack { accepted: true })",
			"Json(Ack { accepted: true }).into_response()",
		);
	fs::write(&src, more_acks).unwrap();
	fs::write(root.join("wire.json"), &lock).unwrap();
	run("check", routes, true);
	run("lock", routes, true);
	fs::write(&src, source).unwrap();
	assert!(run("check", routes, false).contains("removed response 204"));
	// A query also used in a JSON body must keep its positional checks there.
	let shared = source.replace("async fn ping()", "async fn ping(_: Json<Search>)");
	fs::write(&src, &shared).unwrap();
	run("lock", routes, true);
	fs::write(
		&src,
		shared.replace("verbose: Option<bool>", "verbose: Option<bool>, limit: Option<u32>"),
	)
	.unwrap();
	assert!(run("check", routes, false).contains("positional fields"));
	fs::write(root.join("wire.json"), &lock).unwrap();
	for (from, to, reason) in [
		("verbose: Option<bool>", "verbose: Option<bool>, limit: u32", "limit"),
		(
			"StatusCode::SERVICE_UNAVAILABLE",
			"StatusCode::NOT_FOUND",
			"added response 404",
		),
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
		(
			"Path(item): Path<ItemId>",
			"Path((_, item)): Path<(String, ItemId)>",
			"unsupported path parameter id",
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
		("text/vtt; charset=utf-8", "application/json", "opaque response media"),
		(
			"text/vtt; charset=utf-8",
			"application/problem+json",
			"opaque response media",
		),
		("/ping", "/{{ping}}", "template"),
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
		"null" => value.is_null(),
		"number" => value.is_number(),
		other => panic!("unverified keyword {other}"),
	}
}
