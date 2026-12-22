//! Shared release checks formerly implemented by `ffi/release/package.py`.

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{
	collections::BTreeMap,
	fs,
	path::{Path, PathBuf},
	process::Command,
};

const WEB_CONSUMER: &str = include_str!("../../release/web-consumer.mjs");

/// Print Cargo facts in the format consumed by GitHub Actions.
pub fn facts(manifest: &Path, tag: Option<&str>) -> Result<()> {
	let manifest = manifest
		.canonicalize()
		.with_context(|| format!("reading {}", manifest.display()))?;
	let metadata = command(
		"cargo",
		&[
			"metadata",
			"--format-version",
			"1",
			"--no-deps",
			"--manifest-path",
			&manifest.to_string_lossy(),
		],
		manifest.parent(),
	)?;
	let metadata: Value = serde_json::from_slice(&metadata).context("cargo metadata was not JSON")?;
	let package = metadata["packages"]
		.as_array()
		.and_then(|p| {
			p.iter()
				.find(|p| Path::new(p["manifest_path"].as_str().unwrap_or("")) == manifest)
		})
		.context("manifest is a virtual manifest")?;
	let name = package["name"].as_str().context("package has no name")?;
	let version = package["version"].as_str().context("package has no version")?;
	let lib = package["targets"]
		.as_array()
		.and_then(|targets| {
			targets.iter().find(|t| {
				t["kind"].as_array().is_some_and(|k| {
					k.iter()
						.any(|v| matches!(v.as_str(), Some("lib" | "rlib" | "dylib" | "cdylib" | "staticlib")))
				})
			})
		})
		.and_then(|t| t["name"].as_str())
		.context("package has no library")?
		.replace('-', "_");
	let tag_name = format!("{name}-v{version}");
	if let Some(expected) = tag.filter(|tag| !tag.is_empty()) {
		ensure!(
			expected == tag_name,
			"release tag {expected:?} does not match {tag_name}: check Cargo.toml before tagging"
		);
	}
	let examples = package["targets"]
		.as_array()
		.map(|targets| {
			targets
				.iter()
				.filter(|t| t["kind"].as_array().is_some_and(|k| k.iter().any(|v| v == "example")))
				.filter_map(|t| t["name"].as_str())
				.collect::<Vec<_>>()
		})
		.unwrap_or_default();
	let module = lib
		.split('_')
		.map(|part| {
			let mut chars = part.chars();
			chars
				.next()
				.map(|c| c.to_uppercase().collect::<String>())
				.unwrap_or_default()
				+ chars.as_str()
		})
		.collect::<String>();
	println!(
		"name={name}\nversion={version}\nlib={lib}\nmodule={module}\ntag={tag_name}\nexamples={}",
		serde_json::to_string(&examples)?
	);
	Ok(())
}

/// Compare the package trees produced by two hosts byte-for-byte.
pub fn same(first: &Path, second: &Path) -> Result<()> {
	let a = files(first)?;
	let b = files(second)?;
	ensure!(!a.is_empty(), "{} holds no packages", first.display());
	ensure!(
		a.keys().eq(b.keys()),
		"the builds hold different packages: {:?} against {:?}",
		a.keys().collect::<Vec<_>>(),
		b.keys().collect::<Vec<_>>()
	);
	let different = a
		.iter()
		.filter(|(name, path)| fs::read(path).ok() != b.get(*name).and_then(|p| fs::read(p).ok()))
		.map(|(name, _)| name.clone())
		.collect::<Vec<_>>();
	ensure!(
		different.is_empty(),
		"a rebuild made other bytes:\n{}",
		different.join("\n")
	);
	println!("{} files rebuilt byte for byte", a.len());
	Ok(())
}

fn files(root: &Path) -> Result<BTreeMap<String, PathBuf>> {
	let mut out = BTreeMap::new();
	walk(root, root, &mut out)?;
	Ok(out)
}
fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, PathBuf>) -> Result<()> {
	for item in fs::read_dir(dir)? {
		let path = item?.path();
		let relative = path.strip_prefix(root)?.to_string_lossy().replace('\\', "/");
		if relative.split('/').any(|part| part == "std-maven") {
			continue;
		}
		if path.is_dir() {
			walk(root, &path, out)?;
		} else if path.is_file() && relevant(&relative) {
			out.insert(relative, path);
		}
	}
	Ok(())
}
fn relevant(path: &str) -> bool {
	let parts = path.split('/').collect::<Vec<_>>();
	let name = parts.last().copied().unwrap_or_default();
	let extension = name.rsplit_once('.').map(|(_, ext)| ext);
	let under = |directory: &str| parts.first().is_some_and(|part| *part == directory);
	let nested = |directory: &str| parts.len() >= 2 && parts[..parts.len() - 1].contains(&directory);
	(under("wheels") && name.ends_with(".whl"))
		|| (under("sdist") && name.ends_with(".tar.gz"))
		|| (under("static") && name.ends_with(".a"))
		|| (under("go") && name.ends_with(".a"))
		|| (nested("@v") && (matches!(name, "list" | "go.mod" | "go.sum" | "info") || name.ends_with(".zip")))
		|| (under("c") && matches!(extension, Some("gz" | "zip")))
		|| (under("android") && name.ends_with(".so"))
		|| (under("android-symbols") && name.ends_with(".so"))
		|| (under("symbols") && name.ends_with(".zip"))
		|| (under("jvm") && extension.is_some())
		|| (under("maven") && extension.is_some())
		|| (under("default")
			&& parts
				.get(1)
				.is_some_and(|part| *part == "android" || *part == "android-symbols" || *part == "jvm")
			&& extension.is_some())
		|| name.ends_with(".tgz")
		|| name.ends_with(".cdx.json")
}

/// Print a package size table and enforce a registry cap.
pub fn sizes(title: &str, registry: Option<&str>, percent: u64, paths: &[PathBuf]) -> Result<()> {
	let cap = match registry {
		Some("npm") => Some(192 * 1024 * 1024),
		Some("pypi") => Some(100 * 1024 * 1024),
		Some("github") => Some(2 * 1024 * 1024 * 1024),
		Some("go") => Some(500 * 1024 * 1024),
		Some(other) => bail!("unknown registry {other}"),
		None => None,
	};
	let mut rows = Vec::new();
	for path in paths {
		ensure!(path.exists(), "{} is no package to report the size of", path.display());
		let (size, unpacked) = package_sizes(path)?;
		rows.push((
			path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
			size,
			unpacked,
		));
	}
	ensure!(!rows.is_empty(), "{title}: no package to report the size of");
	if let Some(cap) = cap {
		println!(
			"### {title}\n\nEach against {}'s limit of {:.2} MiB{}.\n\n| Package | Size | Unpacked | Share of cap |\n| --- | ---: | ---: | ---: |",
			registry.unwrap_or_default(),
			cap as f64 / 1_048_576.0,
			if registry == Some("go") {
				", packed and unpacked"
			} else {
				""
			}
		);
	} else {
		println!("### {title}\n\n| Package | Size | Unpacked |\n| --- | ---: | ---: |");
	}
	for (name, size, unpacked) in &rows {
		let used = if registry == Some("go") {
			(*size).max(*unpacked)
		} else {
			*size
		};
		if let Some(cap) = cap {
			println!(
				"| `{name}` | {:.2} MiB | {:.2} MiB | {:.2}% |",
				*size as f64 / 1_048_576.0,
				*unpacked as f64 / 1_048_576.0,
				used as f64 / cap as f64 * 100.0
			);
		} else {
			println!(
				"| `{name}` | {:.2} MiB | {:.2} MiB |",
				*size as f64 / 1_048_576.0,
				*unpacked as f64 / 1_048_576.0
			);
		}
		if let Some(cap) = cap {
			ensure!(
				used * 100 <= cap * percent,
				"{name} is {used} bytes, over the {percent}% threshold of {} bytes",
				cap * percent / 100
			);
		}
	}
	if rows.len() > 1 {
		println!(
			"| **Total** | **{:.2} MiB** | **{:.2} MiB** |{}",
			rows.iter().map(|(_, size, _)| *size).sum::<u64>() as f64 / 1_048_576.0,
			rows.iter().map(|(_, _, unpacked)| *unpacked).sum::<u64>() as f64 / 1_048_576.0,
			if cap.is_some() { " |" } else { "" }
		);
	}
	Ok(())
}

fn package_sizes(path: &Path) -> Result<(u64, u64)> {
	if path.is_dir() {
		let mut paths = Vec::new();
		all_files(path, &mut paths)?;
		let size = paths
			.iter()
			.map(|p| fs::metadata(p).map(|m| m.len()))
			.collect::<std::io::Result<Vec<_>>>()?
			.into_iter()
			.sum();
		return Ok((size, size));
	}
	let size = fs::metadata(path)?.len();
	if path
		.file_name()
		.is_some_and(|name| name.to_string_lossy().ends_with(".tgz"))
	{
		let file = fs::File::open(path)?;
		let decoder = flate2::read::GzDecoder::new(file);
		let mut archive = tar::Archive::new(decoder);
		let unpacked = archive
			.entries()?
			.filter_map(Result::ok)
			.filter(|entry| entry.header().entry_type().is_file())
			.map(|entry| entry.header().size().unwrap_or(0))
			.sum();
		Ok((size, unpacked))
	} else {
		Ok((size, size))
	}
}

fn all_files(dir: &Path, paths: &mut Vec<PathBuf>) -> Result<()> {
	for entry in fs::read_dir(dir)? {
		let path = entry?.path();
		if path.is_dir() {
			all_files(&path, paths)?;
		} else if path.is_file() {
			paths.push(path);
		}
	}
	Ok(())
}

/// Check that a pinned rust2 commit is a first-parent cut on its release branch.
pub fn release_pin(repo: &str, sha: &str) -> Result<()> {
	ensure!(
		sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
		"{sha:?} is no full commit SHA: pin rust2 by one"
	);
	let dir = tempfile::tempdir()?;
	command("git", &["init", "-q"], Some(dir.path()))?;
	command(
		"git",
		&["fetch", "-q", "--filter=tree:0", repo, "release"],
		Some(dir.path()),
	)?;
	let root = "250bf78b9bf9c4354c8f1fb9f9783c0d9ba19709";
	let status = Command::new("git")
		.current_dir(dir.path())
		.args(["merge-base", "--is-ancestor", root, "FETCH_HEAD"])
		.status()?;
	ensure!(status.success(), "{repo}'s release branch lacks its root cut {root}");
	let cuts = String::from_utf8(command(
		"git",
		&["rev-list", "--first-parent", "FETCH_HEAD", &format!("^{root}")],
		Some(dir.path()),
	)?)?;
	ensure!(
		sha == root || cuts.lines().any(|line| line == sha),
		"rust2 {sha} is no cut on {repo}'s release branch, so a tagged build refuses it"
	);
	Ok(())
}

/// Select the newest release used as the changelog and semver baseline.
pub fn previous(manifest: &Path, repository: &str, out: &Path) -> Result<()> {
	let manifest = manifest
		.canonicalize()
		.with_context(|| format!("reading {}", manifest.display()))?;
	let metadata = command(
		"cargo",
		&[
			"metadata",
			"--format-version",
			"1",
			"--no-deps",
			"--manifest-path",
			&manifest.to_string_lossy(),
		],
		manifest.parent(),
	)?;
	let metadata: Value = serde_json::from_slice(&metadata)?;
	let package = metadata["packages"]
		.as_array()
		.and_then(|p| {
			p.iter()
				.find(|p| Path::new(p["manifest_path"].as_str().unwrap_or("")) == manifest)
		})
		.context("manifest is a virtual manifest")?;
	let name = package["name"].as_str().context("package has no name")?;
	let version = package["version"].as_str().context("package has no version")?;
	let releases = command(
		"gh",
		&["api", "--paginate", "--slurp", &format!("repos/{repository}/releases")],
		None,
	)?;
	let pages: Vec<Vec<Value>> = serde_json::from_slice(&releases)?;
	let mut versions = pages
		.into_iter()
		.flatten()
		.filter(|r| !r["draft"].as_bool().unwrap_or(false))
		.filter_map(|r| {
			r["tag_name"]
				.as_str()
				.and_then(|tag| tag.strip_prefix(&format!("{name}-v")))
				.filter(|v| parse_semver(v).is_some())
				.map(str::to_owned)
		})
		.collect::<Vec<_>>();
	versions.sort_by_key(|v| semver_key(v));
	let current = semver_key(version);
	let previous = versions.iter().rfind(|v| semver_key(v) < current).cloned();
	let baseline = versions
		.iter()
		.rfind(|v| semver_key(v) < current && compatible_version(v, version))
		.cloned();
	for (role, selected) in [("previous", previous), ("baseline", baseline)] {
		if let Some(version) = selected {
			let dir = out.join(role);
			fs::create_dir_all(&dir)?;
			let tag = format!("{name}-v{version}");
			let output = Command::new("gh")
				.args([
					"release",
					"download",
					&tag,
					"--repo",
					repository,
					"--pattern",
					"api.json",
					"--dir",
				])
				.arg(&dir)
				.args(["--clobber"])
				.output()?;
			ensure!(
				output.status.success() && dir.join("api.json").is_file(),
				"release {tag} has no api.json asset: {}",
				String::from_utf8_lossy(&output.stderr)
			);
			println!("{role}={version}");
		} else {
			println!("{role}=");
		}
	}
	Ok(())
}

fn parse_semver(version: &str) -> Option<(u64, u64, u64, u64, u64)> {
	let (base, pre) = version.split_once('-').map_or((version, None), |(a, b)| (a, Some(b)));
	let mut numbers = base.split('.');
	let parse = |value: Option<&str>| {
		value
			.filter(|value| !value.is_empty() && (value == &"0" || !value.starts_with('0')))?
			.parse()
			.ok()
	};
	let key = (parse(numbers.next())?, parse(numbers.next())?, parse(numbers.next())?);
	if numbers.next().is_some() {
		return None;
	}
	let (rank, number) = match pre {
		None => (3, 0),
		Some(pre) => {
			let (label, number) = pre.split_once('.')?;
			let rank = match label {
				"alpha" => 0,
				"beta" => 1,
				"rc" => 2,
				_ => return None,
			};
			if number.is_empty() || (number != "0" && number.starts_with('0')) {
				return None;
			}
			(rank, number.parse().ok()?)
		}
	};
	Some((key.0, key.1, key.2, rank, number))
}
fn semver_key(version: &str) -> (u64, u64, u64, u64, u64) {
	parse_semver(version).unwrap_or((0, 0, 0, 0, 0))
}
fn compatible_version(old: &str, new: &str) -> bool {
	let a = semver_key(old);
	let b = semver_key(new);
	a.3 == 3
		&& b.3 == 3
		&& (0..3)
			.find_map(|i| {
				[a.0, a.1, a.2]
					.get(i)
					.zip([b.0, b.1, b.2].get(i))
					.filter(|(x, y)| **x != 0 || **y != 0)
					.map(|(x, y)| x == y)
			})
			.unwrap_or(true)
}

/// Install packed Web tarballs and run a supplied TypeScript check as a consumer would.
pub fn consume_web(dist: &Path, check: Option<&Path>, native: Option<&Path>, chrome: Option<&str>) -> Result<()> {
	let chrome = chrome.context("consume-web requires --chrome")?;
	ensure!(
		Path::new(chrome).is_file(),
		"Chrome executable {chrome:?} not found; pass --chrome with its path"
	);
	let dist = dist
		.canonicalize()
		.with_context(|| format!("reading {}", dist.display()))?;
	let dir = tempfile::tempdir()?;
	let mut dependencies = serde_json::Map::new();
	for folder in [dist.clone(), dist.join("std")] {
		if !folder.is_dir() {
			continue;
		}
		for entry in fs::read_dir(folder)? {
			let path = entry?.path();
			if path.extension().is_some_and(|x| x == "tgz") {
				let package = Command::new("tar")
					.args(["-xOf"])
					.arg(&path)
					.arg("package/package.json")
					.output()?;
				ensure!(package.status.success(), "cannot read {}", path.display());
				let json: Value = serde_json::from_slice(&package.stdout)?;
				dependencies.insert(
					json["name"].as_str().context("tarball has no package name")?.into(),
					Value::String(format!("file:{}", path.display())),
				);
			}
		}
	}
	ensure!(!dependencies.is_empty(), "{} holds no npm tarballs", dist.display());
	let package_name: String = serde_json::from_slice::<Value>(&fs::read(dist.join("npm/package.json"))?)?["name"]
		.as_str()
		.context("npm/package.json has no package name")?
		.into();
	if let Some(check) = check {
		ensure!(
			check.join("check.ts").is_file(),
			"{}/check.ts is missing",
			check.display()
		);
		copy_tree(check, dir.path())?;
		for entry in walk_files(dir.path())? {
			if entry.extension().is_some_and(|x| x == "ts") {
				let source = fs::read_to_string(&entry)?;
				fs::write(&entry, rewrite_web_imports(&source, &package_name))?;
			}
		}
	} else {
		fs::write(
			dir.path().join("check.ts"),
			format!(
				"import * as binding from {}; await binding.load();",
				serde_json::to_string(&package_name)?
			),
		)?;
	}
	fs::write(
		dir.path().join("package.json"),
		serde_json::to_vec_pretty(&serde_json::json!({
			"private": true,
			"type": "module",
			"dependencies": dependencies,
			"devDependencies": {
				"vite": "8.3.8",
				"webpack": "5.112.2",
				"webpack-cli": "7.3.1",
				"playwright-core": "1.65.2"
			}
		}))?,
	)?;
	let install = Command::new("npm")
		.args(["install", "--no-audit", "--no-fund", "--ignore-scripts"])
		.current_dir(dir.path())
		.output()?;
	ensure!(
		install.status.success(),
		"npm install failed: {}",
		String::from_utf8_lossy(&install.stderr)
	);
	let run = Command::new("node").arg("check.ts").current_dir(dir.path()).output()?;
	ensure!(
		run.status.success(),
		"Node failed on the installed package: {}",
		String::from_utf8_lossy(&run.stderr)
	);
	if check.is_some()
		&& let Some(native) = native
	{
		ensure!(
			fs::read(native)? == run.stdout,
			"installed package differs from native output"
		);
	}
	for (name, command) in [
		("Deno", vec!["deno", "run", "--allow-read", "--allow-env", "check.ts"]),
		("Bun", vec!["bun", "check.ts"]),
	] {
		let result = Command::new(command[0])
			.args(&command[1..])
			.current_dir(dir.path())
			.output()
			.with_context(|| format!("running {name}"))?;
		ensure!(
			result.status.success(),
			"{name} failed on the installed package: {}",
			String::from_utf8_lossy(&result.stderr)
		);
		if check.is_some()
			&& let Some(native) = native
		{
			ensure!(
				fs::read(native)? == result.stdout,
				"{name}'s installed package differs from native output"
			);
		}
	}
	fs::write(
		dir.path().join("browser.js"),
		format!(
			"import {{ load }} from {};\ntry {{\n    if (\"process\" in globalThis) throw new Error(\"the browser page has a process shim\");\n    if (new URLSearchParams(location.search).has(\"check\")) await import(\"./check.ts\");\n    else await load();\n    globalThis.rust2ConsumerResult = {{ error: null }};\n}} catch (error) {{\n    globalThis.rust2ConsumerResult = {{ error: error?.stack ?? String(error) }};\n}}\n",
			serde_json::to_string(&package_name)?
		),
	)?;
	fs::write(
		dir.path().join("index.html"),
		"<!doctype html><meta charset=\"utf-8\"><script type=\"module\" src=\"./browser.js\"></script>\n",
	)?;
	fs::write(
		dir.path().join("vite.config.js"),
		"export default { base: \"./\", build: { target: \"es2024\", assetsInlineLimit: 0 } };\n",
	)?;
	fs::write(
		dir.path().join("strip-types.cjs"),
		"module.exports = (source) => require(\"node:module\").stripTypeScriptTypes(source);\n",
	)?;
	fs::write(
		dir.path().join("webpack.config.js"),
		"import { fileURLToPath } from \"node:url\";\nexport default { mode: \"production\", entry: \"./browser.js\", target: [\"web\", \"es2024\"], module: { rules: [{ test: /\\.ts$/, exclude: /node_modules/, loader: fileURLToPath(new URL(\"./strip-types.cjs\", import.meta.url)) }] }, experiments: { outputModule: true }, output: { module: true, path: fileURLToPath(new URL(\"./webpack\", import.meta.url)), filename: \"browser.js\" } };\n",
	)?;
	fs::write(dir.path().join("web-consumer.mjs"), WEB_CONSUMER)?;
	command(
		"npx",
		&["--no-install", "vite", "build", "--logLevel", "warn"],
		Some(dir.path()),
	)?;
	command("npx", &["--no-install", "webpack", "--no-stats"], Some(dir.path()))?;
	fs::write(
		dir.path().join("webpack/index.html"),
		"<!doctype html><meta charset=\"utf-8\"><script type=\"module\" src=\"./browser.js\"></script>\n",
	)?;
	let mut browser = Command::new("node");
	browser.current_dir(dir.path()).arg("web-consumer.mjs").arg(chrome);
	if check.is_some() {
		browser.arg("--check");
	}
	let output = browser.output().context("running the Web browser consumer")?;
	ensure!(
		output.status.success(),
		"browser consumer failed: {}",
		String::from_utf8_lossy(&output.stderr)
	);
	if check.is_some()
		&& let Some(native) = native
	{
		let expected = fs::read(native)?;
		let transcripts: Value = serde_json::from_slice(&output.stdout)?;
		if let Some(object) = transcripts.as_object() {
			for (name, transcript) in object {
				ensure!(
					expected == transcript.as_str().unwrap_or("").as_bytes(),
					"{name}'s browser output differs from native output"
				);
			}
		}
	}
	Ok(())
}

fn rewrite_web_imports(source: &str, package: &str) -> String {
	let mut out = String::with_capacity(source.len());
	let mut rest = source;
	while let Some(start) = rest.find("./web/") {
		out.push_str(&rest[..start]);
		rest = &rest[start + 6..];
		let end = rest.find(".ts").unwrap_or(rest.len());
		let module = &rest[..end];
		out.push_str(package);
		if module != "index" {
			out.push('/');
			out.push_str(module);
		}
		if end < rest.len() {
			out.push_str(&rest[end + 3..end + 3]);
			rest = &rest[end + 3..];
		} else {
			rest = "";
		}
	}
	out.push_str(rest);
	out
}

fn copy_tree(from: &Path, to: &Path) -> Result<()> {
	for entry in fs::read_dir(from)? {
		let entry = entry?;
		let source = entry.path();
		let target = to.join(entry.file_name());
		if source.is_dir() {
			fs::create_dir_all(&target)?;
			copy_tree(&source, &target)?;
		} else {
			fs::copy(source, target)?;
		}
	}
	Ok(())
}

fn walk_files(root: &Path) -> Result<Vec<PathBuf>> {
	let mut files = Vec::new();
	for entry in fs::read_dir(root)? {
		let path = entry?.path();
		if path.is_dir() {
			files.extend(walk_files(&path)?);
		} else {
			files.push(path);
		}
	}
	Ok(files)
}

/// Print an API changelog, retaining the stable headings used by release workflows.
pub fn changes(old: Option<&Path>, new: &Path, since: &str) -> Result<()> {
	let current: Value = serde_json::from_slice(&fs::read(new)?)?;
	if old.is_none() {
		println!("## API\n\nThe first release.\n");
		return Ok(());
	}
	let previous: Value = serde_json::from_slice(&fs::read(old.unwrap())?)?;
	let old_items = flatten_api(&previous);
	let new_items = flatten_api(&current);
	let added = new_items
		.keys()
		.filter(|k| !old_items.contains_key(*k))
		.cloned()
		.collect::<Vec<_>>();
	let removed = old_items
		.keys()
		.filter(|k| !new_items.contains_key(*k))
		.cloned()
		.collect::<Vec<_>>();
	let changed = new_items
		.keys()
		.filter(|k| old_items.get(*k).is_some_and(|old| old != &new_items[*k]))
		.cloned()
		.collect::<Vec<_>>();
	println!("## API\n");
	if !since.is_empty() {
		println!("Changes since {since}.\n");
	}
	if !added.is_empty() {
		println!(
			"### Added\n\n{}\n",
			added.iter().map(|x| format!("- `{x}`")).collect::<Vec<_>>().join("\n")
		);
	}
	if !removed.is_empty() {
		println!(
			"### Removed\n\n{}\n",
			removed
				.iter()
				.map(|x| format!("- `{x}`"))
				.collect::<Vec<_>>()
				.join("\n")
		);
	}
	if !changed.is_empty() {
		println!(
			"### Changed\n\n{}\n",
			changed
				.iter()
				.map(|x| format!("- `{x}`"))
				.collect::<Vec<_>>()
				.join("\n")
		);
	}
	if added.is_empty() && removed.is_empty() && changed.is_empty() {
		println!("No API changes.\n");
	}
	Ok(())
}
fn flatten_api(api: &Value) -> BTreeMap<String, String> {
	let mut out = BTreeMap::new();
	let Some(object) = api.get("api").and_then(Value::as_object) else {
		return out;
	};
	let targets = object
		.get("targets")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();
	let name = |kind: &str, index: usize| -> Option<String> {
		object
			.get(kind)?
			.as_array()?
			.get(index)?
			.get("shown")
			.or_else(|| object.get(kind)?.as_array()?.get(index)?.get("path"))
			.map(api_path)
	};
	for (kind, label) in [
		("records", "struct"),
		("enums", "enum"),
		("objects", "type"),
		("callbacks", "trait"),
		("functions", "fn"),
		("constants", "const"),
	] {
		let Some(values) = object.get(kind).and_then(Value::as_array) else {
			continue;
		};
		for value in values {
			let Some(path) = value.get("shown").or_else(|| value.get("path")).map(api_path) else {
				continue;
			};
			let label = if kind == "functions" { accessor(value) } else { label };
			out.insert(format!("{label} `{path}`"), normalize_api(value, &targets, &name));
			if kind != "functions" {
				for method in value.get("methods").and_then(Value::as_array).into_iter().flatten() {
					if let Some(method_path) = method.get("shown").or_else(|| method.get("path")).map(api_path) {
						out.insert(
							format!("{} `{method_path}`", accessor(method)),
							normalize_api(method, &targets, &name),
						);
					}
				}
			}
		}
	}
	out
}

fn api_path(value: &Value) -> String {
	value
		.as_array()
		.map(|parts| parts.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("::"))
		.or_else(|| value.as_str().map(str::to_owned))
		.unwrap_or_default()
}

fn accessor(value: &Value) -> &'static str {
	value
		.get("access")
		.and_then(|access| access.get("Field"))
		.and_then(|field| field.get("set"))
		.and_then(Value::as_bool)
		.map_or("fn", |set| if set { "set" } else { "get" })
}

fn normalize_api(value: &Value, targets: &[Value], names: &impl Fn(&str, usize) -> Option<String>) -> String {
	fn resolve(value: &Value, targets: &[Value], names: &impl Fn(&str, usize) -> Option<String>) -> Value {
		match value {
			Value::Object(object) => {
				if let Some(on) = object.get("on").and_then(Value::as_u64) {
					let mut clone = object.clone();
					clone.insert(
						"on".into(),
						Value::Array(
							targets
								.iter()
								.enumerate()
								.filter(|(i, _)| on & (1 << i) != 0)
								.map(|(_, target)| target.clone())
								.collect(),
						),
					);
					return resolve(&Value::Object(clone), targets, names);
				}
				if object.len() == 1 {
					if let Some(index) = object
						.get("Record")
						.and_then(Value::as_u64)
						.and_then(|i| usize::try_from(i).ok())
					{
						return serde_json::json!({"Record": names("records", index)});
					}
					if let Some(index) = object
						.get("Enum")
						.and_then(Value::as_u64)
						.and_then(|i| usize::try_from(i).ok())
					{
						return serde_json::json!({"Enum": names("enums", index)});
					}
					if let Some(index) = object
						.get("Object")
						.and_then(Value::as_u64)
						.and_then(|i| usize::try_from(i).ok())
					{
						return serde_json::json!({"Object": names("objects", index)});
					}
					if let Some(values) = object.get("Callback").and_then(Value::as_array)
						&& let Some(index) = values
							.first()
							.and_then(Value::as_u64)
							.and_then(|i| usize::try_from(i).ok())
					{
						let mut callback = vec![Value::String(names("callbacks", index).unwrap_or_default())];
						callback.extend(values.iter().skip(1).map(|value| resolve(value, targets, names)));
						return serde_json::json!({"Callback": callback});
					}
				}
				if let Some(made) = object.get("Made").and_then(Value::as_object)
					&& let Some(index) = made
						.get("object")
						.and_then(Value::as_u64)
						.and_then(|i| usize::try_from(i).ok())
				{
					let mut made = made.clone();
					made.insert(
						"object".into(),
						Value::String(names("objects", index).unwrap_or_default()),
					);
					return serde_json::json!({"Made": made});
				}
				Value::Object(
					object
						.iter()
						.filter(|(key, _)| {
							!matches!(
								key.as_str(),
								"docs"
									| "span"
									| "methods"
									| "leaf"
									| "leaf_eq"
									| "leaf_hash"
									| "leaf_sized"
									| "sizes"
									| "no_block"
									| "no_foreign_callback"
									| "trivial_drop"
									| "read"
									| "unfrozen"
									| "copy"
							)
						})
						.map(|(key, value)| (key.clone(), resolve(value, targets, names)))
						.collect(),
				)
			}
			Value::Array(values) => Value::Array(values.iter().map(|value| resolve(value, targets, names)).collect()),
			value => value.clone(),
		}
	}
	resolve(value, targets, names).to_string()
}

fn command(program: &str, args: &[&str], cwd: Option<&Path>) -> Result<Vec<u8>> {
	let mut command = Command::new(program);
	command.args(args);
	if let Some(cwd) = cwd {
		command.current_dir(cwd);
	}
	let output = command.output().with_context(|| format!("running {program}"))?;
	ensure!(
		output.status.success(),
		"{program} failed: {}",
		String::from_utf8_lossy(&output.stderr).trim()
	);
	Ok(output.stdout)
}
