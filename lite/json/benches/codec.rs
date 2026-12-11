//! Runtime cost of lite-json against serde_json on the same types: a moq-auth-like token claim
//! set and a moq-net-like stats snapshot, each written and read.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use swole::bench;

fn is_zero(value: &u64) -> bool {
	*value == 0
}

lite_json::reflect! {
	#[derive(Clone, Serialize, Deserialize)]
	#[serde(rename_all = "camelCase")]
	#[reflect(rename_all = "camelCase")]
	struct Claims {
		root: String,
		#[serde(default, skip_serializing_if = "Vec::is_empty")]
		#[reflect(default, skip_serializing_if = Vec::is_empty)]
		publish: Vec<String>,
		#[serde(default, skip_serializing_if = "Vec::is_empty")]
		#[reflect(default, skip_serializing_if = Vec::is_empty)]
		subscribe: Vec<String>,
		#[serde(rename = "exp", default, skip_serializing_if = "Option::is_none")]
		#[reflect(rename = "exp", default, skip_serializing_if = Option::is_none)]
		expires: Option<u64>,
		#[serde(rename = "iat", default, skip_serializing_if = "Option::is_none")]
		#[reflect(rename = "iat", default, skip_serializing_if = Option::is_none)]
		issued: Option<u64>,
		cluster: bool,
		role: Role,
	}

	#[derive(Clone, Copy, Serialize, Deserialize)]
	#[serde(rename_all = "lowercase")]
	#[reflect(rename_all = "lowercase")]
	enum Role {
		Publisher,
		Subscriber,
	}

	#[derive(Clone, Default, Serialize, Deserialize)]
	#[serde(default)]
	#[reflect(default)]
	struct Counters {
		#[serde(skip_serializing_if = "is_zero")]
		#[reflect(skip_serializing_if = is_zero)]
		bytes: u64,
		#[serde(skip_serializing_if = "is_zero")]
		#[reflect(skip_serializing_if = is_zero)]
		frames: u64,
		#[serde(skip_serializing_if = "is_zero")]
		#[reflect(skip_serializing_if = is_zero)]
		groups: u64,
		#[serde(skip_serializing_if = "is_zero")]
		#[reflect(skip_serializing_if = is_zero)]
		dropped: u64,
		latency: f64,
	}

	#[derive(Clone, Serialize, Deserialize)]
	struct Stats {
		session: String,
		tracks: BTreeMap<String, Counters>,
		total: Counters,
	}
}

fn claims() -> Claims {
	Claims {
		root: "demo/room".into(),
		publish: vec!["alice".into(), "alice/camera".into()],
		subscribe: vec!["".into()],
		expires: Some(1_765_000_000),
		issued: Some(1_764_990_000),
		cluster: false,
		role: Role::Publisher,
	}
}

fn stats() -> Stats {
	let counters = |n: u64| Counters {
		bytes: n * 1200,
		frames: n * 30,
		groups: n,
		dropped: n % 3,
		latency: n as f64 * 0.25,
	};
	Stats {
		session: "relay-1/session-42".into(),
		tracks: (0..16).map(|i| (format!("track-{i}"), counters(i))).collect(),
		total: counters(120),
	}
}

#[bench(setup = claims)]
fn claims_encode_lite(value: &Claims) -> String {
	lite_json::to_string(value)
}

#[bench(setup = claims)]
fn claims_encode_serde(value: &Claims) -> String {
	serde_json::to_string(value).unwrap()
}

fn claims_json() -> String {
	serde_json::to_string(&claims()).unwrap()
}

#[bench(setup = claims_json)]
#[expect(clippy::ptr_arg, reason = "swole lends the setup\'s own String")]
fn claims_decode_lite(json: &String) -> Claims {
	lite_json::from_str(json).unwrap()
}

#[bench(setup = claims_json)]
#[expect(clippy::ptr_arg, reason = "swole lends the setup\'s own String")]
fn claims_decode_serde(json: &String) -> Claims {
	serde_json::from_str(json).unwrap()
}

#[bench(setup = stats)]
fn stats_encode_lite(value: &Stats) -> String {
	lite_json::to_string(value)
}

#[bench(setup = stats)]
fn stats_encode_serde(value: &Stats) -> String {
	serde_json::to_string(value).unwrap()
}

fn stats_json() -> String {
	serde_json::to_string(&stats()).unwrap()
}

#[bench(setup = stats_json)]
#[expect(clippy::ptr_arg, reason = "swole lends the setup\'s own String")]
fn stats_decode_lite(json: &String) -> Stats {
	lite_json::from_str(json).unwrap()
}

#[bench(setup = stats_json)]
#[expect(clippy::ptr_arg, reason = "swole lends the setup\'s own String")]
fn stats_decode_serde(json: &String) -> Stats {
	serde_json::from_str(json).unwrap()
}

fn main() {
	swole::main();
}
