use super::*;

const INPUT: &str = r#"
temurin = "temurin-21.0.13+9.0.LTS"
[pins]
quest-cli = "github:kixel-ai/quest"
jdk = "java"
nodejs = "node"
ts = "http:ts"
pyright = "npm:pyright"
[unpinned]
git = "provided by host"
[drifts]
pyright = { from = "2", to = "1" }
[helpers]
uv = "3"
"http:mingw" = "4"
[http]
ts = { url = "ts-{{ version }}", strip_components = 1, bin_path = "lib" }
mingw = { url = "gcc" }
[settings]
locked = true
[env]
RUST2_TOOLS = "mise"
"#;
const TAGS: &str = "object\trefs/tags/v1.2.3\ncommit\trefs/tags/v1.2.3^{}\ncommit\trefs/tags/v1.2.3-beta";

fn versions() -> Versions {
	[
		("quest-cli", "commit"),
		("jdk", "21.0.13.0.2+1"),
		("git", "2"),
		("nodejs", "24"),
		("ts", "7"),
		("pyright", "2"),
	]
	.into_iter()
	.map(|(k, v)| (k.into(), v.into()))
	.collect()
}

#[test]
fn generated_config_tracks_both_inputs() {
	let text = generate(versions(), INPUT, TAGS).unwrap();
	let parsed: Table = toml::from_str(&text).unwrap();
	assert_eq!(parsed["settings"]["locked"].as_bool(), Some(true));
	assert_eq!(parsed["env"]["RUST2_TOOLS"].as_str(), Some("mise"));
	let tools = parsed["tools"].as_table().unwrap();
	assert_eq!(tools.len(), 7);
	for (key, value) in [
		("node", "24"),
		("java", "temurin-21.0.13+9.0.LTS"),
		("github:kixel-ai/quest", "1.2.3"),
		("npm:pyright", "1"),
		("uv", "3"),
	] {
		assert_eq!(tools[key].as_str(), Some(value));
	}
	assert_eq!(tools["http:mingw"]["version"].as_str(), Some("4"));
	let ts = &tools["http:ts"];
	assert_eq!(ts["version"].as_str(), Some("7"));
	assert_eq!(ts["url"].as_str(), Some("ts-{{ version }}"));
	assert_eq!(ts["strip_components"].as_integer(), Some(1));
	assert_eq!(ts["bin_path"].as_str(), Some("lib"));
}

#[test]
fn require_one_release_commit() {
	assert_eq!(release("commit", "commit\trefs/tags/v2.0.0").unwrap(), "2.0.0");
	assert!(release("object", TAGS).is_err());
	assert!(release("missing", TAGS).is_err());
	assert!(release("commit", &format!("{TAGS}\ncommit\trefs/tags/v2.0.0")).is_err());
}

#[test]
fn reject_unmapped_and_expired_inputs() {
	for (name, value) in [
		("new", Some("1")),
		("nodejs", None),
		("git", None),
		("pyright", Some("3")),
		("jdk", Some("21.0.1")),
		("jdk", Some("21.0.14+1")),
		("jdk", Some("21.0+13")),
	] {
		let mut tools = versions();
		if let Some(value) = value {
			tools.insert(name.into(), value.into());
		} else {
			tools.remove(name);
		}
		assert!(generate(tools, INPUT, TAGS).is_err(), "{name} {value:?}");
	}
	for invalid in [
		INPUT.replace("nodejs =", "git ="),
		INPUT.replace("\"node\"", "\"uv\""),
		INPUT.replace("strip_components", "strip"),
		INPUT.replace("ts = {", "other = {"),
	] {
		assert!(generate(versions(), &invalid, TAGS).is_err(), "{invalid}");
	}
}

#[test]
fn failed_relock_restores_config_lock_and_nested_graphs() {
	let temp = tempfile::tempdir().unwrap();
	let root = temp.path();
	let graphs = root.join(GRAPHS);
	fs::create_dir_all(graphs.join("npm")).unwrap();
	let graph = graphs.join("npm/package.json");
	for file in [root.join(CONFIG), root.join(LOCK), graph.clone()] {
		fs::write(file, "original").unwrap();
	}
	let text = generate(versions(), INPUT, TAGS).unwrap();
	assert!(check(root, &text).is_err());
	let mut called = false;
	let result = fix(root, &text, || {
		called = true;
		check(root, &text)?;
		fs::write(root.join(LOCK), "new")?;
		fs::remove_file(&graph)?;
		fs::write(graphs.join("added"), "new")?;
		Err(Error::msg("lock verification failed".into()))
	});
	assert!(called && result.is_err());
	for file in [root.join(CONFIG), root.join(LOCK), graph] {
		assert_eq!(fs::read_to_string(file).unwrap(), "original");
	}
	assert!(!graphs.join("added").exists());
	fix(root, &text, || fs::write(root.join(LOCK), "new").map_err(Error::from)).unwrap();
	check(root, &text).unwrap();
	assert_eq!(fs::read_to_string(root.join(LOCK)).unwrap(), "new");
}
