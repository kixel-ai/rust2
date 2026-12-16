//! Run as a binary in the pinned moq-auth crate. Each column is the native
//! re-encoding or null on refusal. All three writers always emit objects.
use moq_auth::{Claims, Grant, Scope};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn native<T: DeserializeOwned + Serialize>(sample: &str) -> Option<Value> {
	serde_json::from_str::<T>(sample)
		.ok()
		.map(|v| serde_json::to_value(v).unwrap())
}

fn main() {
	let deepest = ["a"; 32].join("/");
	let mut cases = vec![
		json!({}),
		json!([]),
		json!(["demo"]),
		json!(null),
		json!("token"),
		json!({"unknown":true}),
		json!({"root":""}),
		json!({"root":"room"}),
		json!({"mounts":{}}),
		json!({"mounts":{"a":"b"}}),
		json!({"put":"/one//two/","get":""}),
		json!({"put":["/one//two/"],"get":[""]}),
		json!({"put":["*"]}),
		json!({"get":["a/**"]}),
		json!({"put":[],"subscribe":[]}),
		json!({"publish":["one"],"get":["two"]}),
		json!({"put":null,"publish":["room"]}),
		json!({"publish":[]}),
		json!({"publish":"one"}),
		json!({"publish":[""]}),
		json!({"publish":["one/**"],"subscribe":["**"]}),
		json!({"subscribe":["a","a/b","b","a"]}),
		json!({"publish":["z/**","a/**"]}),
		json!({"publish":["a/**","a/b/**"]}),
		json!({"publish":[r"a\/b/**",r"b\\/**"]}),
		json!({"publish":[deepest]}),
		json!({"publish":[format!("{deepest}/**")]}),
		json!({"publish":[format!("{deepest}/a")]}),
		json!({"iss":{"source":[null,true,12]},"sub":[1,"bookkeeping"]}),
		json!({"iss":null,"sub":false}),
		json!({"exp":0,"iat":1,"nbf":18446744073u64,"jti":"id"}),
		json!({"exp":18446744074u64}),
		json!({"exp":-1}),
		json!({"iat":0.5}),
		json!({"jti":""}),
		json!({"jti":"a b"}),
		json!({"jti":"a".repeat(129)}),
		json!({"expires":18446744073u64,"revalidate":60}),
		json!({"expires":18446744074u64}),
		json!({"revalidate":1.5}),
		json!({"revalidate":0}),
		json!({"revalidate":"1"}),
		json!({"peer":true}),
		json!({"peer":false}),
		json!({"link":"upstream"}),
		json!({"link":"other"}),
		json!({"link":"peer","peer":false}),
		json!({"link":"peer","peer":true}),
		json!({"publish":{"path":["**"],"exclude_hidden":["a/**"]}}),
		json!({"publish":{"path":[""],"exclude_hidden":[]}}),
		json!({"publish":{"path":[],"exclude_hidden":null}}),
		json!({"publish":{"path":[],"rate":3,"exclude_hidden":["*"]}}),
		json!({"publish":{"path":[],"rate":3,"exclude_hidden":["x"]}}),
		json!({"subscribe":{"path":[""],"exclude_hidden":["x"]}}),
		json!({"publish":[["**"],5]}),
	];
	for key in [
		"put",
		"get",
		"root",
		"publish",
		"subscribe",
		"iat",
		"exp",
		"nbf",
		"jti",
		"expires",
		"revalidate",
		"tier",
		"label",
		"link",
		"peer",
		"mounts",
	] {
		cases.push(json!({(key):null}));
	}
	for text in [
		"*", "a/*", "**/a", "a/*/**", "/**", "/x", "x/", "a//b", r"a\x", r"a\/**",
	] {
		cases.push(json!({"publish":[text]}));
	}
	let rates: Value = serde_json::from_str(include_str!("../../rate.json")).unwrap();
	cases.extend(rates["valid"].as_array().unwrap().iter().map(|v| v["input"].clone()));
	cases.extend(rates["invalid"].as_array().unwrap().iter().cloned());
	for case in cases {
		let text = case.to_string();
		println!(
			"{}",
			json!([
				case,
				native::<Claims>(&text),
				native::<Scope>(&text),
				native::<Grant>(&text)
			])
		);
	}
	// Keep each operation set a singleton so HashSet iteration is deterministic.
	fn probe<T: DeserializeOwned + Serialize>(name: &str, cases: &[Value]) {
		for case in cases {
			println!("{}", json!([name, case, native::<T>(&case.to_string())]));
		}
	}
	probe::<moq_auth::Access>(
		"access::Access",
		&[
			json!(["a", "a/b"]),
			json!(["a/**"]),
			json!({"path":["room"],"rate":9}),
			json!({"path":[]}),
		],
	);
	probe::<moq_auth::lease::Reason>("lease::Reason", &[json!("dropped"), json!("other"), json!(5)]);
	probe::<moq_auth::Refusal>(
		"refusal::Refusal",
		&[
			json!({"reason":"expired","tier":"a/b","root":"/a//b/"}),
			json!({"reason":"future","tier":null}),
			json!({"reason":"expired","tier":"a//b"}),
			json!({"reason":"expired","root":false}),
		],
	);
	let request = json!({"id":"i","node":"n","transport":"quic","path":"p","event":"connect"});
	let mut remote = request.clone();
	remote["remote"] = json!("[::1]:443");
	let mut invalid = remote.clone();
	invalid["remote"] = json!("no-port");
	probe::<moq_auth::Request>("request::Request", &[request, remote, invalid]);
	for seconds in [json!(-1.5), json!(0), json!(1.75), json!("1")] {
		probe::<moq_auth::Event>(
			"request::Event",
			&[json!({"event":"end","reason":"expired","duration":seconds,"bytes":{"sent":1,"received":2}})],
		);
	}
	for expires in [json!(-1), json!(null), json!(18446744074u64), json!(0.25)] {
		probe::<moq_auth::Peer>(
			"request::Peer",
			&[json!({"name":"n","issuer":"i","fingerprint":"f","expires":expires})],
		);
	}
	let key = json!({"alg":"EdDSA","kid":"test","key_ops":["verify"],"kty":"OKP","crv":"Ed25519","x":"AQ=="});
	let mut invalid = key.clone();
	invalid["d"] = Value::Null;
	probe::<moq_auth::Jwk>("key::Jwk", &[key.clone(), invalid.clone()]);
	probe::<moq_auth::Key>("key::Key", &[key.clone(), invalid.clone()]);
	probe::<moq_auth::KeySet>(
		"set::KeySet",
		&[json!({"keys":[key]}), json!({"keys":[invalid]}), json!([])],
	);
	probe::<moq_auth::KeyMaterial>(
		"key::KeyMaterial",
		&[
			json!({"kty":"oct","k":""}),
			json!({"kty":"oct","k":"?"}),
			json!({"kty":"oct","k":"AQ"}),
			json!({"kty":"RSA","e":"AQ","n":"AQ","oth":[]}),
			json!({"kty":"RSA","e":"AQ","n":"AQ","d":"AQ"}),
			json!({"kty":"RSA","e":"AQ","n":"AQ","d":"AQ","p":"AQ","q":"AQ","dp":"AQ","dq":"AQ","qi":"AQ"}),
		],
	);
}
