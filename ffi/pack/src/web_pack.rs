//! Build and pack a Web export while retaining the exporter and extractor stages.

use anyhow::{Context, Result, ensure};
use rust2_step::Staged;
use serde_json::Value;
use std::{
	fs,
	path::{Path, PathBuf},
	process::Command,
};

const TARGET: &str = "wasm32-wasip1";

/// Run the Web packager. The staged binaries stay borrowed by the closure until every Cargo
/// invocation and generated package has completed, so Cargo cannot remove a helper in use.
pub fn run(args: &[String]) -> Result<()> {
	let manifest = PathBuf::from(value(args, "--manifest-path")?)
		.canonicalize()
		.with_context(|| "reading --manifest-path")?;
	let out = absolute(Path::new(value(args, "--out")?))?;
	let scope = value(args, "--scope")?;
	let root = PathBuf::from(value(args, "--rust2-root")?).canonicalize()?;
	let package = package_info(&manifest)?;
	if let Some(version) = option(args, "--version") {
		ensure!(
			version == package.version,
			"{} is {}, not the release's {version}",
			package.name,
			package.version
		);
	}
	for path in ["export", "npm", "packages", "std", "std-written"] {
		let path = out.join(path);
		if path.exists() {
			fs::remove_dir_all(path)?;
		}
	}
	for entry in out.read_dir().into_iter().flatten().flatten() {
		let path = entry.path();
		if path.extension().is_some_and(|x| x == "tgz") {
			fs::remove_file(path)?;
		}
	}
	fs::create_dir_all(&out)?;

	let ffi = stage(&root, &root.join("ffi/cli/Cargo.toml"), "rust2-ffi")?;
	let extract = stage(&root, &root.join("nightly/extract/Cargo.toml"), "rust2-extract")?;
	let result = (|| {
		let export = out.join("export");
		run_export(&ffi, &extract, &manifest, &export, args)?;
		let wasm = build_wasm(&manifest, &export, &package, args)?;
		let npm = make_web_package(&export.join("web"), &wasm, None, &out, scope, &package)?;
		let std = pack_std(&ffi, &out)?;
		// Keep a machine-readable record beside the tarballs. This is intentionally independent
		// of the source checkout and is stable across runners.
		fs::write(
			out.join("packages.json"),
			serde_json::to_vec_pretty(&serde_json::json!({
				"name": format!("@{scope}/{}", package.name),
				"wasm": wasm.strip_prefix(&out).unwrap_or(&wasm),
				"web": npm.file_name(),
				"std": std.file_name(),
			}))?,
		)?;
		if let Some(example) = option(args, "--example").filter(|x| !x.is_empty()) {
			build_example(&manifest, &out, example, args)?;
		}
		Ok::<_, anyhow::Error>(())
	})();
	let export = out.join("export");
	let cleanup = if !export.exists() {
		Ok(())
	} else {
		fs::remove_dir_all(export)
	};
	let result = result.and(cleanup.map_err(Into::into));
	// Explicitly drop the stages after the callback, then remove only our generated tree.
	drop(extract);
	drop(ffi);
	result
}

/// Pack the aggregate and per-crate Web packages from an already generated family export.
pub fn family(args: &[String]) -> Result<()> {
	let manifest = PathBuf::from(value(args, "--manifest-path")?).canonicalize()?;
	let export = PathBuf::from(value(args, "--export")?).canonicalize()?;
	let wasm = PathBuf::from(value(args, "--wasm")?).canonicalize()?;
	let reduced = option(args, "--reduced")
		.map(PathBuf::from)
		.map(|p| p.canonicalize())
		.transpose()?;
	let out = absolute(Path::new(value(args, "--out")?))?;
	let scope = value(args, "--scope")?;
	let package = package_info(&manifest)?;
	let _tarball = make_web_package(&export.join("web"), &wasm, reduced.as_deref(), &out, scope, &package)?;
	let npm = out.join("npm");
	let packages = make_family_packages(&npm, &export, scope, reduced.as_deref())?;
	let mut paths = vec![npm];
	paths.extend(packages);
	println!("{}", serde_json::to_string(&paths)?);
	Ok(())
}

struct Package {
	name: String,
	lib: String,
	version: String,
}
fn package_info(manifest: &Path) -> Result<Package> {
	let output = Command::new("cargo")
		.args(["metadata", "--format-version", "1", "--no-deps", "--manifest-path"])
		.arg(manifest)
		.output()?;
	ensure!(
		output.status.success(),
		"cargo metadata failed: {}",
		String::from_utf8_lossy(&output.stderr)
	);
	let json: Value = serde_json::from_slice(&output.stdout)?;
	let package = json["packages"]
		.as_array()
		.and_then(|p| {
			p.iter()
				.find(|p| Path::new(p["manifest_path"].as_str().unwrap_or("")) == manifest)
		})
		.context("manifest is a virtual manifest")?;
	let lib = package["targets"]
		.as_array()
		.and_then(|t| {
			t.iter().find(|t| {
				t["kind"].as_array().is_some_and(|k| {
					k.iter()
						.any(|x| matches!(x.as_str(), Some("lib" | "cdylib" | "staticlib")))
				})
			})
		})
		.and_then(|t| t["name"].as_str())
		.context("package has no library")?
		.replace('-', "_");
	Ok(Package {
		name: package["name"].as_str().context("package has no name")?.into(),
		lib,
		version: package["version"].as_str().context("package has no version")?.into(),
	})
}

fn stage(root: &Path, manifest: &Path, name: &str) -> Result<Staged> {
	let mut command = Command::new("cargo");
	command
		.args([
			"build",
			"--locked",
			"--release",
			"--quiet",
			"--message-format=json-render-diagnostics",
			"--manifest-path",
		])
		.arg(manifest);
	if name == "rust2-extract" {
		command.current_dir(root.join("nightly")).env_remove("RUSTUP_TOOLCHAIN");
	} else {
		command.current_dir(root);
	}
	Staged::build(&root.join(".work/stage/rust2-pack"), &mut command, name).with_context(|| format!("staging {name}"))
}

fn run_export(ffi: &Staged, extract: &Staged, manifest: &Path, out: &Path, args: &[String]) -> Result<()> {
	let mut command = Command::new(ffi.path());
	command
		.env("RUST2_EXTRACT", extract.path())
		.args(["--manifest-path"])
		.arg(manifest)
		.args(["--target", TARGET, "--out"])
		.arg(out)
		.args(["--no-baseline"]);
	command.arg("--");
	command.args(feature_args(args, true)?);
	let status = command.status().context("running rust2-ffi")?;
	ensure!(status.success(), "rust2-ffi failed with {status}");
	Ok(())
}

fn build_wasm(manifest: &Path, export: &Path, package: &Package, args: &[String]) -> Result<PathBuf> {
	let target = export.join("target");
	let mut command = Command::new("cargo");
	command
		.current_dir(manifest.parent().unwrap_or(Path::new(".")))
		.args(["build", "--locked", "--release", "--manifest-path"])
		.arg(export.join("Cargo.toml"))
		.args(["--target", TARGET, "--target-dir"])
		.arg(&target);
	command.args(feature_args(args, true)?);
	if let Some(level) = release_opt_level(manifest)? {
		command.env("CARGO_PROFILE_RELEASE_OPT_LEVEL", level);
	}
	let output = command.output().context("building wasm")?;
	ensure!(
		output.status.success(),
		"wasm build failed: {}",
		String::from_utf8_lossy(&output.stderr)
	);
	let path = target
		.join(TARGET)
		.join("release")
		.join(format!("{}.wasm", package.lib));
	ensure!(path.is_file(), "wasm build wrote no {}", path.display());
	Ok(path)
}

fn make_web_package(
	web: &Path,
	wasm: &Path,
	reduced: Option<&Path>,
	out: &Path,
	scope: &str,
	package: &Package,
) -> Result<PathBuf> {
	ensure!(web.is_dir(), "rust2-ffi wrote no Web package at {}", web.display());
	let npm = out.join("npm");
	if npm.exists() {
		fs::remove_dir_all(&npm)?;
	}
	fs::create_dir_all(&npm)?;
	for entry in fs::read_dir(web)? {
		let path = entry?.path();
		if path.extension().is_some_and(|ext| ext == "js" || ext == "ts")
			|| path.file_name().is_some_and(|name| name == "package.json")
		{
			fs::copy(&path, npm.join(path.file_name().unwrap()))?;
		}
	}
	let mut manifest: Value = serde_json::from_slice(&fs::read(npm.join("package.json"))?)?;
	manifest["name"] = Value::String(format!("@{scope}/{}", package.name));
	manifest["version"] = Value::String(package.version.clone());
	let files = manifest["files"]
		.as_array_mut()
		.context("Web package has no files list")?;
	let wasm_name = format!("{}.wasm", package.lib);
	fs::copy(wasm, npm.join(&wasm_name))?;
	if !files.iter().any(|item| item == &wasm_name) {
		files.push(Value::String(wasm_name));
	}
	if let Some(reduced) = reduced {
		let name = format!("{}.default.wasm", package.lib);
		fs::copy(reduced, npm.join(&name))?;
		if !files.iter().any(|item| item == &name) {
			files.push(Value::String(name.clone()));
		}
		let exports = manifest["exports"]
			.as_object_mut()
			.context("Web package has no exports")?;
		exports.insert(format!("./{name}"), Value::String(format!("./{name}")));
	}
	fs::write(npm.join("package.json"), serde_json::to_vec_pretty(&manifest)?)?;
	pack_npm(&npm, out)
}

fn make_family_packages(npm: &Path, export: &Path, scope: &str, reduced: Option<&Path>) -> Result<Vec<PathBuf>> {
	let mut manifest: Value = serde_json::from_slice(&fs::read(npm.join("package.json"))?)?;
	let root = manifest["name"].as_str().context("Web package has no name")?.to_owned();
	let version = manifest["version"]
		.as_str()
		.context("Web package has no version")?
		.to_owned();
	let api: Value = serde_json::from_slice(&fs::read(export.join("api.json"))?)?;
	let lib = api["names"]["C"]["prefix"]
		.as_str()
		.context("API has no C prefix")?
		.to_owned();
	let parent = npm.parent().context("Web package has no parent")?.join("packages");
	if parent.exists() {
		fs::remove_dir_all(&parent)?;
	}
	fs::create_dir_all(&parent)?;
	let eligible = reduced.map(|_| default_bindings(export));
	let names = api["names"]["TypeScript"]
		.as_object()
		.context("API has no TypeScript names")?;
	let mut result = Vec::new();
	for (crate_name, directory) in names {
		let crate_name = crate_name.strip_prefix("crate ").unwrap_or(crate_name);
		let directory = directory.as_str().context("TypeScript package name is not a string")?;
		let source = export.join("web/packages").join(directory);
		if !source.is_dir() {
			continue;
		}
		let package_name = format!("@{scope}/{directory}");
		let target = parent.join(directory);
		fs::create_dir_all(&target)?;
		for file in ["index.js", "index.d.ts"] {
			let text = fs::read_to_string(source.join(file))?;
			let text = rewrite_family_imports(&text, &root);
			let text = if file == "index.js" && reduced.is_some() {
				let full = eligible.as_ref().is_some_and(|set| set.contains(crate_name));
				format!(
					"import {{ register }} from \"{root}/module-select\";\nimport url from \"{root}/module-{}\";\nregister(url, {});\n{text}",
					if full { "default" } else { "all" },
					!full
				)
			} else {
				text
			};
			fs::write(target.join(file), text)?;
		}
		let metadata = serde_json::json!({
			"name": package_name,
			"version": version,
			"files": ["index.js", "index.d.ts"],
			"exports": {".": {"types": "./index.d.ts", "default": "./index.js"}},
			"dependencies": {root.clone(): version},
			"sideEffects": if reduced.is_some() { serde_json::json!(["./index.js"]) } else { serde_json::json!(false) },
		});
		fs::write(target.join("package.json"), serde_json::to_vec_pretty(&metadata)?)?;
		result.push(target);
	}
	if reduced.is_some() {
		let index = npm.join("index.js");
		let source = fs::read_to_string(&index)?;
		let url = format!("new URL(\"./{lib}.wasm\", import.meta.url)");
		fs::write(
			&index,
			format!(
				"import {{ selected }} from \"./module-select.js\";\n{}",
				source.replace(&url, "selected()")
			),
		)?;
		for (variant, filename) in [
			("all", format!("{lib}.wasm")),
			("default", format!("{lib}.default.wasm")),
		] {
			fs::write(
				npm.join(format!("module-{variant}.js")),
				format!("export default new URL(\"./{filename}\", import.meta.url);\n"),
			)?;
			fs::write(
				npm.join(format!("module-{variant}.d.ts")),
				"declare const url: URL; export default url;\n",
			)?;
		}
		fs::write(
			npm.join("module-select.js"),
			format!(
				r#"let all, reduced;
export function register(url, full) {{
    if (full) all = url;
    else reduced = url;
}}
export function selected() {{
    if (!all && globalThis.process?.versions?.node && import.meta.resolve) {{
        let self;
        try {{ self = import.meta.resolve("{root}/module-select"); }} catch {{}}
        if (self === import.meta.url) all = new URL("{lib}.wasm", self);
    }}
    if (!all && !reduced) throw new Error("Import a binding package before calling load()");
    return all ?? reduced;
}}
"#
			),
		)?;
		fs::write(
			npm.join("module-select.d.ts"),
			"export declare function register(url: URL, full: boolean): void; export declare function selected(): URL;\n",
		)?;
		let mut forwarded = "export * from \"./index.js\";\n".to_owned();
		if source.contains(" as default") {
			forwarded.push_str("export { default } from \"./index.js\";\n");
		}
		fs::write(
			npm.join("index-all.js"),
			format!(
				"import {{ register }} from \"./module-select.js\"; import url from \"./module-all.js\"; register(url, true); {forwarded}"
			),
		)?;
		fs::write(npm.join("index-all.d.ts"), forwarded)?;
		let exports = manifest["exports"]
			.as_object_mut()
			.context("Web package has no exports")?;
		exports.insert(
			".".into(),
			serde_json::json!({"types":"./index-all.d.ts", "default":"./index-all.js"}),
		);
		manifest["sideEffects"] = serde_json::json!(["./index-all.js"]);
		fs::write(npm.join("package.json"), serde_json::to_vec_pretty(&manifest)?)?;
	}
	Ok(result)
}

fn default_bindings(export: &Path) -> std::collections::BTreeSet<String> {
	let api: Value = serde_json::from_slice(&fs::read(export.join("api.json")).unwrap_or_default()).unwrap_or_default();
	let targets = api["api"]["targets"].as_array().cloned().unwrap_or_default();
	let full = targets.iter().position(|x| x == "wasm32-wasip1").map(|i| 1_u64 << i);
	let reduced = targets
		.iter()
		.position(|x| x == "wasm32-wasip1@default")
		.map(|i| 1_u64 << i);
	let mut supported = api["api"]["crates"]
		.as_array()
		.into_iter()
		.flatten()
		.filter_map(Value::as_str)
		.map(str::to_owned)
		.collect::<std::collections::BTreeSet<_>>();
	if let (Some(full), Some(reduced)) = (full, reduced)
		&& let Some(object) = api["api"].as_object()
	{
		for values in object.values().filter_map(Value::as_array) {
			for item in values {
				if item["on"]
					.as_u64()
					.is_some_and(|on| on & full != 0 && on & reduced == 0)
					&& let Some(crate_name) = item["home"]["krate"].as_str()
				{
					supported.remove(crate_name);
				}
			}
		}
	}
	supported
}

fn rewrite_family_imports(source: &str, root: &str) -> String {
	let mut out = source.to_owned();
	for marker in ["../../"] {
		while let Some(start) = out.find(marker) {
			let end = out[start + marker.len()..]
				.find(".js")
				.map(|i| start + marker.len() + i);
			let Some(end) = end else {
				break;
			};
			let module = &out[start + marker.len()..end];
			out.replace_range(start..end + 3, &format!("{root}/{module}"));
		}
	}
	out
}
fn pack_std(ffi: &Staged, out: &Path) -> Result<PathBuf> {
	let written = out.join("std-written");
	let status = Command::new(ffi.path()).args(["--std"]).arg(&written).status()?;
	ensure!(status.success(), "rust2-ffi --std failed with {status}");
	let package = written.join("web");
	let result = pack_npm(&package, &out.join("std"));
	let _ = fs::remove_dir_all(written);
	result
}
fn pack_npm(package: &Path, out: &Path) -> Result<PathBuf> {
	fs::create_dir_all(out)?;
	let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
	let output = Command::new(npm)
		.args(["pack", "--silent", "--pack-destination"])
		.arg(out)
		.current_dir(package)
		.output()
		.context("running npm pack")?;
	ensure!(
		output.status.success(),
		"npm pack failed: {}",
		String::from_utf8_lossy(&output.stderr)
	);
	let name = String::from_utf8(output.stdout)?.trim().to_owned();
	let path = out.join(name);
	ensure!(path.is_file(), "npm pack wrote no {}", path.display());
	Ok(path)
}
fn build_example(manifest: &Path, out: &Path, example: &str, args: &[String]) -> Result<()> {
	let target = out.join("native-target");
	let mut command = Command::new("cargo");
	command
		.args(["build", "--locked", "--release", "--manifest-path"])
		.arg(manifest)
		.args(["--example", example, "--target", TARGET, "--target-dir"])
		.arg(&target);
	command.args(feature_args(args, false)?);
	let output = command.output()?;
	ensure!(
		output.status.success(),
		"example build failed: {}",
		String::from_utf8_lossy(&output.stderr)
	);
	let program = target
		.join(TARGET)
		.join("release/examples")
		.join(format!("{example}.wasm"));
	let output = Command::new("node").args(["--no-warnings", "--input-type=module", "-e", "import { WASI } from 'node:wasi'; import { readFileSync } from 'node:fs'; const wasi = new WASI({version: 'preview1', args: [], env: {}, returnOnExit: false}); wasi.start(await WebAssembly.instantiate(await WebAssembly.compile(readFileSync(process.argv[1])), wasi.getImportObject()));"]).arg(&program).output()?;
	ensure!(
		output.status.success(),
		"WASI example failed: {}",
		String::from_utf8_lossy(&output.stderr)
	);
	fs::write(out.join("native.txt"), output.stdout)?;
	let _ = fs::remove_dir_all(target);
	Ok(())
}
fn release_opt_level(manifest: &Path) -> Result<Option<String>> {
	let value: toml::Value = toml::from_str(&fs::read_to_string(manifest)?)?;
	Ok(value
		.get("profile")
		.and_then(|v| v.get("release"))
		.and_then(|v| v.get("opt-level"))
		.is_none()
		.then(|| "s".into()))
}
fn feature_args(args: &[String], web: bool) -> Result<Vec<String>> {
	let excluded = option(args, "--exclude-features")
		.map(serde_json::from_str::<Value>)
		.transpose()?
		.and_then(|value| {
			value
				.get(TARGET)
				.and_then(Value::as_array)
				.map(|items| !items.is_empty())
		})
		.unwrap_or(false);
	let mut result = Vec::new();
	if web {
		result.extend(["--features".into(), "web".into()]);
	}
	match option(args, "--features").filter(|value| !value.is_empty()) {
		Some(features) => result.extend(["--features".into(), features.into()]),
		None if excluded => result.push("--no-default-features".into()),
		None => result.push("--all-features".into()),
	}
	Ok(result)
}
fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
	args.iter()
		.find_map(|arg| arg.strip_prefix(&format!("{name}=")))
		.or_else(|| {
			args.windows(2)
				.find(|pair| pair[0] == name)
				.map(|pair| pair[1].as_str())
		})
}

fn absolute(path: &Path) -> Result<PathBuf> {
	if path.is_absolute() {
		Ok(path.to_owned())
	} else {
		Ok(std::env::current_dir()?.join(path))
	}
}
fn value<'a>(args: &'a [String], name: &str) -> Result<&'a str> {
	option(args, name).with_context(|| format!("usage: missing {name}"))
}
