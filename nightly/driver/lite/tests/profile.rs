//! Profile the profile fixture, whose binary instantiates its library's generic and async
//! code, and check the report against what rustc itself prints of its mono items.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn fixture() -> PathBuf {
	Path::new(&std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets it")).join("tests/profile")
}

/// A target directory and cargo home of the test's own, and no rustc wrapper, as lint.rs's.
fn cargo_env(cmd: &mut Command, name: &str) {
	let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
	let dir = tmp.join(format!("profile-{name}"));
	match std::fs::remove_dir_all(&dir) {
		Err(err) if err.kind() != std::io::ErrorKind::NotFound => panic!("removing {}: {err}", dir.display()),
		_ => {}
	}
	cmd.env("CARGO_TARGET_DIR", dir)
		.env("CARGO_HOME", tmp.join(format!("profile-cargo-home-{name}")))
		.env("RUSTC_WRAPPER", "");
}

fn profile(name: &str, args: &[&str]) -> Output {
	let mut cmd = Command::new(env!("CARGO_BIN_EXE_rust2-lite"));
	cmd.arg("--manifest-path")
		.arg(fixture().join("Cargo.toml"))
		.arg("--profile")
		.args(args);
	cargo_env(&mut cmd, name);
	let output = cmd.output().unwrap();
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	output
}

fn json(name: &str) -> Value {
	let output = profile(name, &["--json"]);
	serde_json::from_slice(&output.stdout).unwrap()
}

fn function<'a>(report: &'a Value, path: &str) -> &'a Value {
	let functions = report["functions"].as_array().unwrap();
	let found: Vec<_> = functions.iter().filter(|f| f["path"] == path).collect();
	assert_eq!(found.len(), 1, "{path} in {report:#}");
	found[0]
}

/// Compare fixture paths with the same separators on Windows and Unix.
fn span(item: &Value) -> String {
	item["span"].as_str().unwrap().replace('\\', "/")
}

/// A function's call sites and how many instances each compiles, by span.
fn spans(function: &Value) -> Vec<(String, u64)> {
	let mut spans: Vec<_> = function["sites"]
		.as_array()
		.unwrap()
		.iter()
		.map(|s| (span(s), s["instances"].as_u64().unwrap()))
		.collect();
	spans.sort();
	spans
}

#[test]
fn ranks_instantiations() {
	let report = json("json");
	let encode = function(&report, "codec::encode");
	assert_eq!(encode["crate"], "codec");
	assert_eq!(span(encode), "codec/src/lib.rs:6:1");
	assert_eq!(encode["kind"], "fn");
	assert_eq!(encode["instances"], 4);
	assert_eq!(encode["hint"], "generic_boundary");
	// The library compiles the `u8` instance `hello` calls, which the binary shares, so the
	// binary's own `u8` call, on line 10, compiles nothing.
	let by: Vec<_> = encode["instantiated_by"]
		.as_array()
		.unwrap()
		.iter()
		.map(|t| (t["crate"].clone(), t["instances"].clone()))
		.collect();
	assert_eq!(by, [("app (bin)".into(), 3.into()), ("codec".into(), 1.into())]);
	assert_eq!(
		spans(encode),
		[
			("app/src/main.rs:11:13".into(), 1),
			("app/src/main.rs:12:13".into(), 1),
			("app/src/main.rs:13:13".into(), 1),
			("codec/src/lib.rs:17:5".into(), 1)
		]
	);
	assert_eq!(
		encode["statements"].as_u64().unwrap() % 4,
		0,
		"four instances of one body"
	);

	// Its one call, in the library's source, compiles its instances in both crates.
	let render = function(&report, "codec::render");
	assert_eq!(render["instances"], 4);
	assert!(render.get("hint").is_none(), "{render:#}");
	assert_eq!(spans(render), [("codec/src/lib.rs:7:5".into(), 4)]);

	let fetch = function(&report, "codec::fetch::{closure#0}");
	assert_eq!(fetch["kind"], "async");
	assert_eq!(fetch["instances"], 2);
	assert_eq!(fetch["hint"], "unboxed_async_boundary");
	// The largest is the `String` instance's, which holds its three words across the await.
	assert!(fetch["state_bytes"].as_u64().unwrap() >= 24, "{fetch:#}");

	// The binary's own generic function, instantiated at two places, crosses no crate.
	let block_on = function(&report, "app::block_on");
	assert_eq!(block_on["instances"], 2);
	assert_eq!(block_on["crate"], "app");
	assert!(block_on.get("hint").is_none(), "{block_on:#}");
	assert_eq!(block_on["sites"].as_array().unwrap().len(), 2);

	let crates: Vec<_> = report["crates"]
		.as_array()
		.unwrap()
		.iter()
		.map(|c| c["name"].as_str().unwrap())
		.collect();
	assert_eq!(crates, ["app (bin)", "codec"]);
}

/// Each crate's instances are those rustc itself prints as it codegens the crate, function
/// by function, in a build apart from rust2-lite's.
#[test]
fn matches_rustc_mono_items() {
	let report = json("rustc");
	let total = |name: &str| {
		let c = report["crates"].as_array().unwrap().iter().find(|c| c["name"] == name);
		c.unwrap_or_else(|| panic!("{name} in {report:#}"))["instances"]
			.as_u64()
			.unwrap()
	};
	for (package, name) in [("codec", "codec"), ("app", "app (bin)")] {
		let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
		cmd.args(["rustc", "-p", package, "--manifest-path"])
			.arg(fixture().join("Cargo.toml"))
			.args(["--", "-Zprint-mono-items=yes"])
			.env_remove("RUSTC_WORKSPACE_WRAPPER");
		cargo_env(&mut cmd, &format!("rustc-{package}"));
		let output = cmd.output().unwrap();
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		let stdout = String::from_utf8(output.stdout).unwrap();
		let fns: Vec<&str> = stdout.lines().filter_map(|l| l.strip_prefix("MONO_ITEM fn ")).collect();
		assert!(!fns.is_empty(), "{stdout}");
		assert_eq!(total(name), fns.len() as u64, "{name}: {stdout}");
		// Rustc prints a crate's own items without its name.
		let (codec, encode, fetch) = match package {
			"codec" => ("", 1, 0),
			_ => ("codec::", 3, 2),
		};
		let count = |prefix: &str| {
			fns.iter()
				.filter(|f| f.starts_with(&format!("{codec}{prefix}")))
				.count()
		};
		assert_eq!(count("encode::<"), encode, "{stdout}");
		assert_eq!(count("hello "), usize::from(package == "codec"), "{stdout}");
		let fetches = fns
			.iter()
			.filter(|f| f.starts_with(&format!("{codec}fetch::<")) && f.contains(">::{closure#0} "))
			.count();
		assert_eq!(fetches, fetch, "{stdout}");
	}
}

/// The text report names each table and its top rows (including hints), and a repeated run, which
/// cargo replays, reports the same.
#[test]
fn text_replays() {
	let mut cmd = Command::new(env!("CARGO_BIN_EXE_rust2-lite"));
	cmd.arg("--manifest-path")
		.arg(fixture().join("Cargo.toml"))
		.arg("--profile");
	cargo_env(&mut cmd, "text");
	let first = cmd.output().unwrap();
	assert!(first.status.success(), "{}", String::from_utf8_lossy(&first.stderr));
	let text = String::from_utf8(first.stdout).unwrap();
	for heading in [
		"# profiled crates",
		"# defining crates",
		"# generic functions",
		"# async state machines",
	] {
		assert!(text.contains(heading), "{text}");
	}

	let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
	let replay = |extra: &[&str]| {
		let mut cmd = Command::new(env!("CARGO_BIN_EXE_rust2-lite"));
		cmd.arg("--manifest-path")
			.arg(fixture().join("Cargo.toml"))
			.arg("--profile")
			.args(extra)
			.env("CARGO_TARGET_DIR", tmp.join("profile-text"))
			.env("CARGO_HOME", tmp.join("profile-cargo-home-text"))
			.env("RUSTC_WRAPPER", "");
		let output = cmd.output().unwrap();
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert!(output.status.success() && !stderr.contains("Compiling"), "{stderr}");
		output
	};

	// Replay the JSON report from the same cached build so the text tables match its top rows.
	let report: Value = serde_json::from_slice(&replay(&["--json"]).stdout).unwrap();
	// Windows MSVC monomorphizes extra alloc generics that push codec::encode past the top-20 cutoff,
	// so verify its hint and source span in the full report as well.
	let encode = function(&report, "codec::encode");
	assert_eq!(encode["hint"], "generic_boundary");
	assert_eq!(span(encode), "codec/src/lib.rs:6:1");

	let functions = report["functions"].as_array().unwrap();
	let normalized = text.replace('\\', "/");
	let mut hinted = 0usize;
	let top_generic = functions.iter().filter(|f| f["kind"] != "async").take(20);
	let top_async = functions.iter().filter(|f| f["kind"] == "async").take(20);
	for f in top_generic.chain(top_async) {
		let bytes = f
			.get("state_bytes")
			.and_then(Value::as_u64)
			.map(|b| format!(" {b}B"))
			.unwrap_or_default();
		let mut line = format!(
			"{} {}{bytes} {} {}",
			f["statements"].as_u64().unwrap(),
			f["instances"].as_u64().unwrap(),
			f["path"].as_str().unwrap(),
			span(f),
		);
		if let Some(hint) = f.get("hint").and_then(Value::as_str) {
			hinted += 1;
			line.push_str(&format!(" [rust_lite::{hint}]"));
		}
		assert!(normalized.lines().any(|l| l == line), "missing `{line}` in:\n{text}");
	}
	assert!(hinted > 0, "expected at least one hinted row in text report:\n{text}");

	// Again, without emptying the target directory.
	let second = replay(&[]);
	assert_eq!(String::from_utf8(second.stdout).unwrap(), text);
}

#[test]
fn json_needs_profile() {
	let output = Command::new(env!("CARGO_BIN_EXE_rust2-lite"))
		.arg("--json")
		.output()
		.unwrap();
	assert!(!output.status.success());
	assert!(String::from_utf8_lossy(&output.stderr).contains("--json needs --profile"));
}
