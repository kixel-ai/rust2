//! Build and pack a Web export while retaining the exporter and extractor stages.

use anyhow::{Context, Result, bail, ensure};
use rust2_step::Staged;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
	process::Command,
};

const TARGET: &str = "wasm32-wasip1";
type FeaturePlan = (Vec<String>, Vec<(String, String, Vec<String>)>);

struct Export<'a> {
	out: Option<&'a Path>,
	api: Option<&'a Path>,
	with_default: Option<&'a Path>,
	features: Option<&'a [String]>,
	unify: Option<&'a [(String, String, Vec<String>)]>,
}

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
	let _ = fs::remove_file(out.join("packages.json"));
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
		ensure_target(&manifest)?;
		let export = out.join("export");
		let profile = release_opt_level(&package.workspace.join("Cargo.toml"))?;
		let reduced = default_args(&manifest, &package, args)?;
		let reduced_api = if let Some((flags, unify)) = &reduced {
			let path = out.join("default.json");
			run_export(
				&ffi,
				&extract,
				&manifest,
				&package,
				args,
				Export {
					out: None,
					api: Some(&path),
					with_default: None,
					features: Some(flags),
					unify: Some(unify),
				},
			)?;
			Some(path)
		} else {
			None
		};
		run_export(
			&ffi,
			&extract,
			&manifest,
			&package,
			args,
			Export {
				out: Some(&export),
				api: None,
				with_default: reduced_api.as_deref(),
				features: None,
				unify: None,
			},
		)?;
		let wasm = build_wasm(&export, &package, profile.as_deref())?;
		let reduced_wasm = if reduced_api.is_some() {
			let default = out.join("default");
			fs::create_dir_all(&default)?;
			run_export(
				&ffi,
				&extract,
				&manifest,
				&package,
				args,
				Export {
					out: Some(&default),
					api: None,
					with_default: None,
					features: reduced.as_ref().map(|(flags, _)| flags.as_slice()),
					unify: reduced.as_ref().map(|(_, unify)| unify.as_slice()),
				},
			)?;
			Some(build_wasm(&default, &package, profile.as_deref())?)
		} else {
			None
		};
		let initial = make_web_package(
			&export.join("web"),
			&wasm,
			reduced_wasm.as_deref(),
			&out,
			scope,
			&package,
		)?;
		let packages = make_family_packages(&out.join("npm"), &export, scope, reduced_wasm.as_deref())?;
		let _ = fs::remove_file(initial);
		let _aggregate = pack_npm(&out.join("npm"), &out)?;
		for package in packages {
			pack_npm(&package, &out)?;
		}
		let _std = pack_std(&ffi, &out)?;
		write_sbom(&export.join("Cargo.toml"), &package, &out)?;
		let percent = option(args, "--size-limit-percent").unwrap_or("100").parse()?;
		let tarballs = fs::read_dir(&out)?
			.filter_map(|entry| entry.ok().map(|entry| entry.path()))
			.filter(|path| path.extension().is_some_and(|extension| extension == "tgz"))
			.collect::<Vec<_>>();
		crate::checks::sizes("Web npm package", Some("npm"), percent, &tarballs)?;
		if let Some(example) = option(args, "--example").filter(|x| !x.is_empty()) {
			build_example(&manifest, &out, example, &package, args)?;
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

fn ensure_target(manifest: &Path) -> Result<()> {
	if Command::new("rustup")
		.arg("--version")
		.output()
		.is_ok_and(|output| output.status.success())
	{
		let output = Command::new("rustup")
			.args(["target", "add", TARGET])
			.current_dir(manifest.parent().unwrap_or(Path::new(".")))
			.output()?;
		ensure!(
			output.status.success(),
			"rustup target add {TARGET} failed: {}",
			String::from_utf8_lossy(&output.stderr)
		);
		return Ok(());
	}
	let output = Command::new("rustc")
		.args(["--print", "sysroot"])
		.current_dir(manifest.parent().unwrap_or(Path::new(".")))
		.output()?;
	ensure!(output.status.success(), "rustc --print sysroot failed");
	let sysroot = PathBuf::from(String::from_utf8(output.stdout)?.trim());
	ensure!(
		sysroot.join("lib/rustlib").join(TARGET).is_dir(),
		"the toolchain building {} has no {TARGET} target, and no rustup can add it",
		manifest.display()
	);
	Ok(())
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
	directory: PathBuf,
	workspace: PathBuf,
	description: Option<String>,
	license: Option<String>,
	repository: Option<String>,
	homepage: Option<String>,
	features: BTreeMap<String, Vec<String>>,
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
		directory: manifest.parent().context("manifest has no parent")?.to_owned(),
		workspace: PathBuf::from(
			json["workspace_root"]
				.as_str()
				.context("metadata has no workspace root")?,
		),
		description: package["description"].as_str().map(str::to_owned),
		license: package["license"].as_str().map(str::to_owned),
		repository: package["repository"].as_str().map(str::to_owned),
		homepage: package["homepage"].as_str().map(str::to_owned),
		features: package["features"]
			.as_object()
			.map(|features| {
				features
					.iter()
					.map(|(name, values)| {
						let values = values
							.as_array()
							.context("package feature list is not an array")?
							.iter()
							.map(|value| {
								value
									.as_str()
									.context("package feature edge is not a string")
									.map(str::to_owned)
							})
							.collect::<Result<Vec<_>>>()?;
						Ok((name.clone(), values))
					})
					.collect::<Result<BTreeMap<_, _>>>()
			})
			.transpose()?
			.unwrap_or_default(),
	})
}

fn stage(root: &Path, manifest: &Path, name: &str) -> Result<Staged> {
	let program = if name == "rust2-extract" && std::env::var_os("RUST2_TOOLCHAIN").is_some() {
		root.join("sh/rustup-cargo.sh")
	} else {
		PathBuf::from("cargo")
	};
	let mut command = Command::new(program);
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
		command.current_dir(root.join("nightly"));
	} else {
		command.current_dir(root);
	}
	for variable in [
		"CARGO",
		"RUSTUP_TOOLCHAIN",
		"RUSTC_WORKSPACE_WRAPPER",
		"CARGO_BUILD_WARNINGS",
	] {
		command.env_remove(variable);
	}
	if name == "rust2-extract" && std::env::var_os("RUST2_TOOLCHAIN").is_some() {
		command.env("RUST2_TOOLCHAIN", std::env::var_os("RUST2_TOOLCHAIN").unwrap());
	}
	Staged::build(&root.join(".work/stage/rust2-pack"), &mut command, name).with_context(|| format!("staging {name}"))
}

fn run_export(
	ffi: &Staged,
	extract: &Staged,
	manifest: &Path,
	package: &Package,
	args: &[String],
	export: Export<'_>,
) -> Result<()> {
	let mut command = Command::new(ffi.path());
	command
		.env("RUST2_EXTRACT", extract.path())
		.args(["--manifest-path"])
		.arg(manifest)
		.args(["--target", TARGET]);
	if let Some(out) = export.out {
		command.args(["--out"]).arg(out);
	} else if let Some(api) = export.api {
		command.args(["--api"]).arg(api);
	} else {
		bail!("Web export needs --out or --api");
	}
	if let Some(default) = export.with_default {
		command.args(["--with-default"]).arg(default);
	}
	command.args(["--no-baseline"]);
	if let Some(unify) = export.unify.filter(|values| !values.is_empty()) {
		command.env("RUST2_FFI_UNIFY", serde_json::to_string(unify)?);
	}
	command.arg("--");
	command.args(
		export
			.features
			.map_or_else(|| feature_args(package, args), |features| Ok(features.to_vec()))?,
	);
	with_web_flags(&mut command);
	let status = command.status().context("running rust2-ffi")?;
	ensure!(status.success(), "rust2-ffi failed with {status}");
	Ok(())
}

fn build_wasm(export: &Path, package: &Package, opt_level: Option<&str>) -> Result<PathBuf> {
	let target = export.join("target");
	let mut command = Command::new("cargo");
	command
		.current_dir(export)
		.args(["build", "--locked", "--release", "--manifest-path"])
		.arg(export.join("Cargo.toml"))
		.args(["--target", TARGET, "--target-dir"])
		.arg(&target);
	command.args(["--features", "web"]);
	if let Some(level) = opt_level {
		command.env("CARGO_PROFILE_RELEASE_OPT_LEVEL", level);
	}
	with_web_flags(&mut command);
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

fn with_web_flags(command: &mut Command) {
	const SIMD: &str = "-Ctarget-feature=+simd128";
	if let Some(flags) = std::env::var_os("CARGO_ENCODED_RUSTFLAGS") {
		let mut value = flags.to_string_lossy().into_owned();
		if !value.is_empty() {
			value.push('\x1f');
		}
		value.push_str(SIMD);
		command.env("CARGO_ENCODED_RUSTFLAGS", value);
	} else if let Some(flags) = std::env::var_os("RUSTFLAGS") {
		command.env("RUSTFLAGS", format!("{} {SIMD}", flags.to_string_lossy()));
	} else {
		command.env("CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS", SIMD);
	}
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
	for license in licenses(package) {
		fs::copy(&license, npm.join(license.file_name().context("license has no name")?))?;
	}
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
	if let Some(description) = &package.description {
		manifest["description"] = Value::String(description.split_whitespace().collect::<Vec<_>>().join(" "));
	}
	if let Some(license) = &package.license {
		manifest["license"] = Value::String(license.clone());
	}
	if let Some(repository) = &package.repository {
		manifest["repository"] = serde_json::json!({"type": "git", "url": format!("git+{repository}")});
	}
	if let Some(homepage) = &package.homepage {
		manifest["homepage"] = Value::String(homepage.clone());
	}
	ensure!(
		manifest
			.get("dependencies")
			.and_then(Value::as_object)
			.is_none_or(|dependencies| dependencies.is_empty()),
		"Web package has dependencies"
	);
	ensure!(
		manifest["peerDependencies"]
			.as_object()
			.is_some_and(|peers| peers.len() == 1 && peers.contains_key("@rust2/std")),
		"Web package must peer-depend on @rust2/std alone"
	);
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
	let files = manifest["files"]
		.as_array_mut()
		.context("Web package has no files list")?;
	for license in licenses(package) {
		let name = license.file_name().context("license has no name")?.to_string_lossy();
		if !files.iter().any(|item| item.as_str() == Some(&name)) {
			files.push(Value::String(name.into_owned()));
		}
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

fn licenses(package: &Package) -> Vec<PathBuf> {
	let mut paths = Vec::new();
	if let Some(path) = package
		.directory
		.join("LICENSE")
		.is_file()
		.then(|| package.directory.join("LICENSE"))
	{
		paths.push(path);
	}
	for entry in fs::read_dir(&package.directory).into_iter().flatten().flatten() {
		let path = entry.path();
		if path.is_file()
			&& path
				.file_name()
				.and_then(|name| name.to_str())
				.is_some_and(|name| matches!(name, "COPYING" | "NOTICE" | "LICENSE-MIT" | "LICENSE-APACHE"))
			&& !paths.contains(&path)
		{
			paths.push(path);
		}
	}
	paths.sort();
	paths
}

fn write_sbom(manifest: &Path, package: &Package, out: &Path) -> Result<()> {
	let output = Command::new("cargo")
		.args([
			"metadata",
			"--locked",
			"--format-version",
			"1",
			"--features",
			"web",
			"--manifest-path",
		])
		.arg(manifest)
		.output()?;
	ensure!(
		output.status.success(),
		"cargo metadata failed: {}",
		String::from_utf8_lossy(&output.stderr)
	);
	let metadata: Value = serde_json::from_slice(&output.stdout)?;
	let packages = metadata["packages"].as_array().cloned().unwrap_or_default();
	let root = format!("pkg:cargo/{}@{}", package.name, package.version);
	let purl = |value: &Value| {
		value["name"]
			.as_str()
			.zip(value["version"].as_str())
			.map(|(name, version)| format!("pkg:cargo/{name}@{version}"))
	};
	let ids = packages
		.iter()
		.filter_map(|value| value["id"].as_str().zip(purl(value)))
		.map(|(id, purl)| (id.to_owned(), purl))
		.collect::<BTreeMap<_, _>>();
	let components = packages.iter().filter_map(|value| {
		let name = value["name"].as_str()?;
		let version = value["version"].as_str()?;
		if name == package.name && version == package.version {
			return None;
		}
		Some(serde_json::json!({"type":"library", "bom-ref": format!("pkg:cargo/{name}@{version}"), "name":name, "version":version, "purl":format!("pkg:cargo/{name}@{version}")}))
	}).collect::<Vec<_>>();
	let dependencies = metadata["resolve"]["nodes"]
		.as_array()
		.into_iter()
		.flatten()
		.filter_map(|node| {
			let id = node["id"].as_str()?;
			let reference = if node["id"] == metadata["resolve"]["root"] {
				root.clone()
			} else {
				ids.get(id)?.clone()
			};
			let depends_on = node["deps"]
				.as_array()
				.into_iter()
				.flatten()
				.filter_map(|dependency| dependency["pkg"].as_str().and_then(|pkg| ids.get(pkg).cloned()))
				.collect::<Vec<_>>();
			Some(serde_json::json!({"ref": reference, "dependsOn": depends_on}))
		})
		.collect::<Vec<_>>();
	let mut document = serde_json::json!({
		"bomFormat": "CycloneDX",
		"specVersion": "1.6",
		"version": 1,
		"serialNumber": "",
		"metadata": {"component": {"type":"library", "bom-ref":root, "name":package.name, "version":package.version, "purl":root}},
		"components": components,
		"dependencies": dependencies,
	});
	let canonical = serde_json::to_vec(&document)?;
	let hash = Sha256::digest(canonical);
	let hex = hash.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
	let serial = format!(
		"urn:uuid:{}-{}-{}-{}-{}",
		&hex[0..8],
		&hex[8..12],
		&hex[12..16],
		&hex[16..20],
		&hex[20..32]
	);
	document["serialNumber"] = Value::String(serial);
	fs::write(out.join("sbom.cdx.json"), serde_json::to_vec_pretty(&document)?)?;
	Ok(())
}
fn build_example(manifest: &Path, out: &Path, example: &str, package: &Package, args: &[String]) -> Result<()> {
	let target = out.join("native-target");
	let mut command = Command::new("cargo");
	command
		.args(["build", "--locked", "--release", "--manifest-path"])
		.arg(manifest)
		.args(["--example", example, "--target", TARGET, "--target-dir"])
		.arg(&target);
	command.args(feature_args(package, args)?);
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
fn feature_args(package: &Package, args: &[String]) -> Result<Vec<String>> {
	let excluded = if let Some(raw) = option(args, "--exclude-features") {
		let value: Value = serde_json::from_str(raw)?;
		value
			.get(TARGET)
			.and_then(Value::as_array)
			.map(|items| {
				items
					.iter()
					.map(|item| {
						item.as_str()
							.context("excluded feature is not a string")
							.map(str::to_owned)
					})
					.collect::<Result<BTreeSet<_>>>()
			})
			.transpose()?
			.unwrap_or_default()
	} else {
		BTreeSet::new()
	};
	if excluded.is_empty() {
		return Ok(match option(args, "--features").filter(|value| !value.is_empty()) {
			Some(features) => vec!["--features".into(), features.into()],
			None if option(args, "--features").is_some() => vec!["--all-features".into()],
			None if package.features.contains_key("default") => vec!["--features".into(), "default".into()],
			None => vec!["--no-default-features".into()],
		});
	}
	let mut selected: BTreeSet<String> = option(args, "--features")
		.filter(|value| !value.is_empty())
		.map(|value| value.replace(',', " ").split_whitespace().map(str::to_owned).collect())
		.unwrap_or_else(|| package.features.keys().cloned().collect());
	if package.features.contains_key("default") {
		selected.insert("default".into());
	}
	for name in selected.union(&excluded) {
		ensure!(
			package.features.contains_key(name),
			"unknown feature {name} for {TARGET}"
		);
	}
	let mut blocked = excluded.clone();
	loop {
		let more: BTreeSet<_> = package
			.features
			.iter()
			.filter(|(_, edges)| edges.iter().any(|edge| blocked.contains(edge)))
			.map(|(name, _)| name.clone())
			.filter(|name| !blocked.contains(name))
			.collect();
		if more.is_empty() {
			break;
		}
		blocked.extend(more);
	}
	let mut pending: Vec<_> = selected.into_iter().collect();
	let mut result = BTreeSet::new();
	let mut seen = BTreeSet::new();
	while let Some(name) = pending.pop() {
		if !seen.insert(name.clone()) || excluded.contains(&name) {
			continue;
		}
		if !blocked.contains(&name) {
			result.insert(name);
			continue;
		}
		for edge in &package.features[&name] {
			ensure!(
				package.features.contains_key(edge),
				"cannot preserve {edge} while splitting feature {name}"
			);
			pending.push(edge.clone());
		}
	}
	let mut args = vec!["--no-default-features".into()];
	if !result.is_empty() {
		args.extend(["--features".into(), result.into_iter().collect::<Vec<_>>().join(",")]);
	}
	Ok(args)
}

fn default_args(manifest: &Path, package: &Package, args: &[String]) -> Result<Option<FeaturePlan>> {
	let limits = option(args, "--exclude-features").unwrap_or("{}");
	let full = feature_args(package, args)?;
	let reduced_args = feature_args(package, &["--exclude-features".into(), limits.into()])?;
	let tree = |flags: &[String]| -> Result<BTreeMap<String, BTreeSet<String>>> {
		let output = Command::new("cargo")
			.args(["tree", "--color", "never", "--manifest-path"])
			.arg(manifest)
			.args([
				"--target",
				TARGET,
				"--prefix",
				"none",
				"--edges",
				"normal,no-proc-macro",
				"--format",
				"{p}|{f}",
			])
			.args(flags)
			.output()?;
		ensure!(
			output.status.success(),
			"cargo tree failed: {}",
			String::from_utf8_lossy(&output.stderr)
		);
		let mut graph = BTreeMap::new();
		for row in String::from_utf8(output.stdout)?.lines() {
			let (label, enabled) = row
				.trim_end_matches(" (*)")
				.rsplit_once('|')
				.context("cargo tree row has no feature separator")?;
			graph
				.entry(label.to_owned())
				.or_insert_with(BTreeSet::new)
				.extend(enabled.split(',').filter(|value| !value.is_empty()).map(str::to_owned));
		}
		Ok(graph)
	};
	let full_tree = tree(&full)?;
	let reduced_tree = tree(&reduced_args)?;
	let Some(root) = full_tree.keys().next() else {
		bail!("cargo tree returned no package")
	};
	if reduced_tree.get(root) == full_tree.get(root) {
		return Ok(None);
	}
	let reduced_root = reduced_tree
		.get(root)
		.context("reduced cargo tree omitted the root package")?;
	let full_root = full_tree
		.get(root)
		.context("full cargo tree omitted the root package")?;
	ensure!(
		reduced_root < full_root,
		"{TARGET}: default features must be a subset of the release features"
	);
	let mut extra = Vec::new();
	for (name, enabled) in reduced_tree {
		if name == *root {
			continue;
		}
		let full_enabled = full_tree
			.get(&name)
			.context("default resolution has no compatible full resolution")?;
		ensure!(
			enabled.is_subset(full_enabled),
			"{TARGET}: {name} has no compatible full resolution"
		);
		let added = full_enabled.difference(&enabled).cloned().collect::<Vec<_>>();
		if !added.is_empty() {
			let mut parts = name.split_whitespace();
			let crate_name = parts.next().unwrap_or(name.as_str()).to_owned();
			let version = parts.next().unwrap_or_default().trim_start_matches('v').to_owned();
			extra.push((crate_name, version, added));
		}
	}
	Ok(Some((reduced_args, extra)))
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

#[cfg(test)]
mod test;
