//! Run inside the pinned hang package. Keep raw input until Serde has seen
//! every key, and distinguish decoding failure from a later writer failure.
use hang::catalog::*;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Document = Catalog<BTreeMap<String, Value>>;

fn probe<T: DeserializeOwned + Serialize>(name: &str, samples: &[&str], skipped: impl Fn(&T) -> Value) {
	for raw in samples {
		let result = serde_json::from_str::<T>(raw);
		let mut row = json!({"type":name, "raw":raw, "read": result.is_ok()});
		if let Ok(value) = result {
			row["skipped"] = skipped(&value);
			row["write"] = json!(serde_json::to_value(value).ok());
		}
		println!("{row}");
	}
}

fn main() {
	probe::<Document>(
		"catalog::root::Catalog",
		&[
			r#"{}"#,
			r#"[]"#,
			r#"null"#,
			r#"{"version":0}"#,
			r#"{"version":4}"#,
			r#"{"version":5}"#,
			r#"{"version":null}"#,
			r#"{"version":-1}"#,
			r#"{"version":4.0}"#,
			r#"{"version":"3"}"#,
			r#"{"version":4,"version":4}"#,
			r#"{"x":1,"\u0078":2}"#,
			r#"{"ext":[{"a":1,"a":1}]}"#,
			r#"{"custom":{"n":[null,1]},"clock":true}"#,
			r#"{"video":[]}"#,
			r#"{"video":null}"#,
			r#"{"video":{}}"#,
			r#"{"video":{"renditions":{},"rotation":null}}"#,
			r#"{"video":{"renditions":{},"rotation":0}}"#,
			r#"{"stats":null}"#,
			r#"{"stats":["s"]}"#,
			r#"{"stats":{"track":"s"},"echo":{"path":"./b"}}"#,
			r#"{"sync":{"clock":null}}"#,
			r#"{"sync":{"clock":[0]}}"#,
			r#"{"sync":{"clock":{"wall":42},"interval":1}}"#,
			r#"{"sync":{"interval":0}}"#,
			r#"{"sync":{"interval":null}}"#,
			r#"{"sync":{"clock":{"wall":1,"timescale":0}}}"#,
			r#"{"include":{"x":{"broadcast":"a/./b"}}}"#,
			r#"{"include":{"x":{"broadcast":"a//b"}}}"#,
			r#"{"include":{"x":["b"]}}"#,
			r#"{"include":{"x":{"version":4}}}"#,
			r#"{"include":{"x":{"version":5}}}"#,
			r#"{"include":{"x":{"version":5,"version":5}}}"#,
			r#"{"include":{"x":{"version":6,"a":1,"a":2}}}"#,
			r#"{"include":{"x":{"version":null,"broadcast":"a"}}}"#,
			r#"{"include":{"x":{"version":3,"broadcast":"a"}}}"#,
			r#"{"json":{"tracks":{"j":{"version":4,"mode":"stream","track":"j","future":1},"k":{"track":"j","mode":"snapshot"}}}}"#,
			r#"{"json":{"tracks":{"j":{"version":5,"mode":null},"k":{"mode":"stream","jitter":0}}}}"#,
			r#"{"json":{"tracks":{"j":{"version":4,"mode":null}}}}"#,
			r#"{"json":{"tracks":{"j":{"version":"5","mode":"stream"}}}}"#,
			r#"{"json":{"tracks":{"j":{"mode":"stream","schema":null}}}}"#,
			r#"{"json":{"tracks":{"j":{"mode":"stream","bitrate":9007199254740992}}}}"#,
			r#"{"binary":{"tracks":{"b":{"mode":"other","track":"renamed","foo":true}}}}"#,
			r#"{"text":{"renditions":{"x":{"format":"vtt","lang":"en"}}}}"#,
			r#"{"thumbnail":{"renditions":{"x":{"mime":"image/png","width":0,"height":1}}}}"#,
			r#"{"video":{"renditions":{"v":{"codec":"vp8","description":"FAB0","container":{"kind":"future","x":0}}}}}"#,
			r#"{"video":{"renditions":{"v":{"codec":"vp8","description":"0"}}}}"#,
			r#"{"video":{"renditions":{"v":{"codec":"vp8","codedWidth":0}}}}"#,
			r#"{"video":{"renditions":{"v":{"version":4,"codec":"vp8","label":null}}}}"#,
			r#"{"video":{"renditions":{"v":{"version":5,"codec":null}}},"audio":{"renditions":{"v":{"codec":"opus","sampleRate":48000,"numberOfChannels":2}}}}"#,
			r#"{"video":{"renditions":{"v":{"codec":"vp8"}}},"audio":{"renditions":{"v":{"codec":"opus","sampleRate":48000,"numberOfChannels":2}}}}"#,
			r#"{"audio":{"renditions":{"a":{"codec":"pcm","sampleRate":1,"numberOfChannels":2,"bitrate":63}}}}"#,
			r#"{"audio":{"renditions":{"a":{"codec":"opus","sampleRate":1,"numberOfChannels":2,"layout":"ambisonic"}}}}"#,
			r#"{"video":{"renditions":{"v":{"version":5}}},"audio":{"renditions":{"a":{"version":6}}},"thumbnail":{"renditions":{"x":{"version":7}}},"text":{"renditions":{"x":{"version":8}}},"json":{"tracks":{"x":{"version":9}}},"binary":{"tracks":{"x":{"version":10}}},"include":{"x":{"version":18446744073709551615}}}"#,
		],
		|doc| {
			let s = &doc.skipped;
			json!({"video":s.video,"audio":s.audio,"thumbnail":s.thumbnail,"text":s.text,"json":s.json,"binary":s.binary,"include":s.include})
		},
	);
	macro_rules! cases {
		($ty:ty, $key:literal, $($raw:literal),+) => {
			probe::<$ty>($key, &[$($raw),+], |_| Value::Null)
		};
	}
	cases!(
		hang::echo::Arrival,
		"echo::Arrival",
		"[0,0]",
		"[1,18446744073709]",
		"[9007199254740992,0]"
	);
	cases!(
		Clock,
		"catalog::clock::Clock",
		"[0]",
		r#"{"wall":9007199254740991}"#,
		r#"{"wall":9007199254740992}"#,
		"[1,0]"
	);
	cases!(
		Container,
		"catalog::container::Container",
		r#"["legacy"]"#,
		r#"{"kind":"raw"}"#,
		r#"{"kind":1}"#,
		r#"{"kind":"cmaf","init":"YQ=="}"#,
		r#"{"kind":"cmaf"}"#,
		r#"{"kind":"other","foo":[]}"#
	);
	cases!(
		Projection,
		"catalog::video::projection::Projection",
		r#"{"kind":"rectilinear","fov":0}"#,
		r#"{"kind":"equirectangular","fov":360}"#,
		r#"{"kind":"equirectangular","fov":null}"#,
		r#"{"kind":"equirectangular","fov":361}"#,
		r#"{"kind":"other","fov":-1}"#
	);
	cases!(
		Extra,
		"catalog::ext::Extra",
		r#"{"media":1,"clock":2,"example":3}"#,
		r#"{"archive":1}"#,
		r#"{"tracks":[]}"#,
		r#"{"audio":null}"#
	);
	cases!(
		VideoCodec,
		"catalog::video::codec::VideoCodec",
		r#""avc1.4D401E""#,
		r#""avc1.xyz""#,
		r#""vp09.01.02.03""#,
		r#""vp09.1""#,
		r#""av01.0.08M.08""#,
		r#""av01.9.08M.08""#,
		r#""hvc1.1.6.L93.B0""#,
		r#""hev1.!""#,
		r#""future""#
	);
	cases!(
		AudioCodec,
		"catalog::audio::codec::AudioCodec",
		r#""mp4a.40.02""#,
		r#""mp4a.40.256""#,
		r#""unknown""#
	);
	cases!(
		hang::health::Observer,
		"health::Observer",
		r#"{"path":"a/b"}"#,
		r#"{"path":"a//b"}"#,
		r#"{"path":"path","identity":""}"#,
		r#"{"path":"","identity":"peer"}"#
	);
	cases!(
		hang::stats::Transport,
		"stats::Transport",
		r#"{"rate":null}"#,
		r#"{"rtt":10,"rate":9007199254740991}"#,
		r#"{"rate":9007199254740992}"#
	);
	for key in [
		"version",
		"video",
		"audio",
		"sync",
		"text",
		"thumbnail",
		"json",
		"binary",
		"stats",
		"echo",
		"include",
		"custom",
	] {
		let mut doc = Document::default();
		doc.ext.insert(key.into(), Value::Null);
		println!(
			"{}",
			json!({"extension":doc.ext,"write":serde_json::to_value(&doc).ok()})
		);
	}
	for track in ["j", "renamed"] {
		for collision in [false, true] {
			let mut config = JsonConfig::new(Mode::Stream);
			config.track = Some(track.into());
			if collision {
				config.extra.insert("version".into(), json!(4));
			}
			let mut doc = Document::default();
			doc.json.insert("j", config).unwrap();
			println!(
				"{}",
				json!({"tracks":doc.json.tracks,"write":serde_json::to_value(&doc).ok()})
			);
		}
	}
}
