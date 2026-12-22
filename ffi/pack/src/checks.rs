//! Shared release checks formerly implemented by `ffi/release/package.py`.

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{
	collections::BTreeMap,
	fs,
	io::{Read, Write},
	path::{Path, PathBuf},
	process::Command,
};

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
	ensure!(
		parse_semver(version).is_some(),
		"unsupported version {version:?}, expected X.Y.Z or X.Y.Z-(alpha|beta|rc).N"
	);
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
	if !different.is_empty() {
		let mut details = different.clone();
		for name in &different {
			let left = a.get(name).unwrap();
			let right = b.get(name).unwrap();
			if name.ends_with(".zip") || name.ends_with(".whl") || name.ends_with(".jar") || name.ends_with(".aar") {
				details.extend(zip_diff(left, right)?);
			}
			if name.ends_with(".a") {
				details.extend(ar_diff(&fs::read(left)?, &fs::read(right)?));
			}
			if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
				details.extend(tar_diff(left, right)?);
			}
		}
		bail!("a rebuild made other bytes:\n{}", details.join("\n"));
	}
	println!("{} files rebuilt byte for byte", a.len());
	Ok(())
}

fn zip_diff(first: &Path, second: &Path) -> Result<Vec<String>> {
	type ZipEntry = (Vec<u8>, Option<zip::DateTime>, Option<u32>);
	fn entries(path: &Path) -> Result<BTreeMap<String, ZipEntry>> {
		let mut archive = zip::ZipArchive::new(fs::File::open(path)?)?;
		let mut out = BTreeMap::new();
		for i in 0..archive.len() {
			let mut entry = archive.by_index(i)?;
			let name = entry.name().to_owned();
			let mut data = Vec::new();
			entry.read_to_end(&mut data)?;
			out.insert(name, (data, entry.last_modified(), entry.unix_mode()));
		}
		Ok(out)
	}
	let left = entries(first)?;
	let right = entries(second)?;
	let names = left
		.keys()
		.chain(right.keys())
		.cloned()
		.collect::<std::collections::BTreeSet<_>>();
	let mut out = Vec::new();
	for name in names {
		let (a, b) = (left.get(&name), right.get(&name));
		if a == b {
			continue;
		}
		out.push(format!(
			"  {name}: {:?} against {:?}",
			a.as_ref().map(|x| (x.0.len(), x.1, x.2)),
			b.as_ref().map(|x| (x.0.len(), x.1, x.2))
		));
		if let (Some(a), Some(b)) = (a, b)
			&& (name.ends_with(".lib") || name.ends_with(".a"))
		{
			out.extend(ar_diff(&a.0, &b.0));
		}
	}
	Ok(out)
}

fn ar_diff(first: &[u8], second: &[u8]) -> Vec<String> {
	fn members(data: &[u8]) -> BTreeMap<String, (Vec<u8>, String, String, String, String)> {
		let mut out = BTreeMap::new();
		if !data.starts_with(b"!<arch>\n") {
			return out;
		}
		let mut offset = 8usize;
		let mut long_names = &[][..];
		while offset + 60 <= data.len() {
			let field = |a, b| String::from_utf8_lossy(&data[offset + a..offset + b]).trim().to_owned();
			let raw_name = field(0, 16);
			let mut name = raw_name.trim_end_matches('/').to_owned();
			let date = field(16, 28);
			let uid = field(28, 34);
			let gid = field(34, 40);
			let mode = field(40, 48);
			let Ok(size) = field(48, 58).parse::<usize>() else {
				break;
			};
			let start = offset + 60;
			let end = start.saturating_add(size);
			if end > data.len() {
				break;
			}
			if name == "//" {
				long_names = &data[start..end];
			} else if let Some(length) = name.strip_prefix("#1/").and_then(|n| n.parse::<usize>().ok()) {
				if start + length > end {
					break;
				}
				name = String::from_utf8_lossy(&data[start..start + length])
					.trim_end_matches('\0')
					.to_owned();
				let content_start = start + length;
				while out.contains_key(&name) {
					name.push('\'');
				}
				out.insert(name, (data[content_start..end].to_vec(), date, uid, gid, mode));
			} else if let Some(index) = name.strip_prefix('/').and_then(|n| n.parse::<usize>().ok()) {
				if index >= long_names.len() {
					break;
				}
				let tail = &long_names[index..];
				let end_name = tail
					.iter()
					.position(|byte| *byte == 0 || *byte == b'\n')
					.unwrap_or(tail.len());
				name = String::from_utf8_lossy(&tail[..end_name])
					.trim_end_matches('/')
					.to_owned();
				while out.contains_key(&name) {
					name.push('\'');
				}
				out.insert(name, (data[start..end].to_vec(), date, uid, gid, mode));
			} else if name != "/" && name != "/SYM64/" {
				while out.contains_key(&name) {
					name.push('\'');
				}
				out.insert(name, (data[start..end].to_vec(), date, uid, gid, mode));
			}
			offset = end + size % 2;
		}
		out
	}
	let left = members(first);
	let right = members(second);
	let names = left
		.keys()
		.chain(right.keys())
		.cloned()
		.collect::<std::collections::BTreeSet<_>>();
	let mut out = Vec::new();
	for name in names {
		let (a, b) = (left.get(&name), right.get(&name));
		if a == b {
			continue;
		}
		if a.is_none() || b.is_none() {
			out.push(format!(
				"  {name}: only in the {}",
				if b.is_none() { "first" } else { "second" }
			));
			continue;
		}
		let a = a.unwrap();
		let b = b.unwrap();
		let at =
			a.0.iter()
				.zip(&b.0)
				.position(|(x, y)| x != y)
				.unwrap_or(a.0.len().min(b.0.len()));
		out.push(format!(
			"  {name}: {} against {} bytes, ({}, {}, {}, {}) against ({}, {}, {}, {}); first differing byte {at}",
			a.0.len(),
			b.0.len(),
			a.1,
			a.2,
			a.3,
			a.4,
			b.1,
			b.2,
			b.3,
			b.4
		));
	}
	out
}

fn tar_diff(first: &Path, second: &Path) -> Result<Vec<String>> {
	fn members(path: &Path) -> Result<BTreeMap<String, Vec<u8>>> {
		let decoder = flate2::read::GzDecoder::new(fs::File::open(path)?);
		let mut archive = tar::Archive::new(decoder);
		let mut out = BTreeMap::new();
		for entry in archive.entries()? {
			let mut entry = entry?;
			let name = entry.path()?.to_string_lossy().into_owned();
			let mut bytes = Vec::new();
			if entry.header().entry_type().is_file() {
				entry.read_to_end(&mut bytes)?;
			} else if let Ok(link) = entry.link_name() {
				bytes = link.unwrap_or_default().to_string_lossy().as_bytes().to_vec();
			}
			out.insert(name, bytes);
		}
		Ok(out)
	}
	let a = members(first)?;
	let b = members(second)?;
	let names = a
		.keys()
		.chain(b.keys())
		.cloned()
		.collect::<std::collections::BTreeSet<_>>();
	let mut out = Vec::new();
	for name in names {
		if a.get(&name) == b.get(&name) {
			continue;
		}
		out.push(format!("  {name}: tar member differs"));
		if name.ends_with(".a")
			&& let (Some(left), Some(right)) = (a.get(&name), b.get(&name))
		{
			out.extend(ar_diff(left, right));
		}
	}
	Ok(out)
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
		|| (nested("@v")
			&& (matches!(name, "list") || name.ends_with(".mod") || name.ends_with(".info") || name.ends_with(".zip")))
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
		let mut name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
		if registry == Some("go")
			&& path.extension().is_some_and(|e| e == "zip")
			&& let Ok(file) = fs::File::open(path)
			&& let Ok(mut zip) = zip::ZipArchive::new(file)
			&& let Ok(entry) = zip.by_index(0)
			&& let Some((module, version)) = entry.name().split_once("@v/")
		{
			name = format!("{module}@{}", version.trim_end_matches('/').trim_end_matches(".zip"));
		}
		rows.push((name, size, unpacked));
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
	}
	if rows.len() > 1 {
		println!(
			"| **Total** | **{:.2} MiB** | **{:.2} MiB** |{}",
			rows.iter().map(|(_, size, _)| *size).sum::<u64>() as f64 / 1_048_576.0,
			rows.iter().map(|(_, _, unpacked)| *unpacked).sum::<u64>() as f64 / 1_048_576.0,
			if cap.is_some() { " |" } else { "" }
		);
	}
	let libraries = paths
		.iter()
		.flat_map(|path| native_libraries(path).unwrap_or_default())
		.collect::<Vec<_>>();
	if !libraries.is_empty() {
		println!("\n| Native library | Raw | Compressed |\n| --- | ---: | ---: |");
		for (name, raw, compressed) in libraries {
			println!(
				"| `{name}` | {:.2} MiB | {:.2} MiB |",
				raw as f64 / 1_048_576.0,
				compressed as f64 / 1_048_576.0
			);
		}
	}
	if let Some(cap) = cap {
		let over = rows
			.iter()
			.filter_map(|(name, size, unpacked)| {
				let used = if registry == Some("go") {
					(*size).max(*unpacked)
				} else {
					*size
				};
				(used * 100 > cap * percent).then(|| {
					format!(
						"{name} is {used} bytes, over the {percent}% threshold of {} bytes",
						cap * percent / 100
					)
				})
			})
			.collect::<Vec<_>>();
		ensure!(over.is_empty(), "{}", over.join("\n"));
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
		.is_some_and(|name| name.to_string_lossy().ends_with(".tgz") || name.to_string_lossy().ends_with(".tar.gz"))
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
	} else if path
		.extension()
		.is_some_and(|e| matches!(e.to_str(), Some("zip" | "whl" | "jar" | "aar")))
	{
		let file = fs::File::open(path)?;
		let mut archive = zip::ZipArchive::new(file)?;
		let mut unpacked = 0;
		for i in 0..archive.len() {
			unpacked += archive.by_index(i)?.size();
		}
		Ok((size, unpacked))
	} else {
		Ok((size, size))
	}
}

fn native_libraries(path: &Path) -> Result<Vec<(String, u64, u64)>> {
	let native = |name: &str| {
		let name = name.strip_suffix(".xz").unwrap_or(name);
		name.ends_with(".so")
			|| name.contains(".so.")
			|| name.ends_with(".dylib")
			|| name.ends_with(".dll")
			|| name.ends_with(".pyd")
			|| name.ends_with(".lib")
			|| name.ends_with(".a")
			|| name.ends_with(".wasm")
			|| name.ends_with(".node")
	};
	if path.is_dir() {
		return Ok(Vec::new());
	}
	if path
		.extension()
		.is_some_and(|e| matches!(e.to_str(), Some("zip" | "whl" | "jar" | "aar")))
	{
		let file = fs::File::open(path)?;
		let mut archive = zip::ZipArchive::new(file);
		let mut out = Vec::new();
		if let Ok(ref mut archive) = archive {
			for i in 0..archive.len() {
				let entry = archive.by_index(i)?;
				if native(entry.name()) {
					out.push((
						format!("{}/{}", path.file_name().unwrap().to_string_lossy(), entry.name()),
						entry.size(),
						entry.compressed_size(),
					));
				}
			}
		}
		return Ok(out);
	}
	if path
		.file_name()
		.is_some_and(|n| n.to_string_lossy().ends_with(".tgz") || n.to_string_lossy().ends_with(".tar.gz"))
	{
		let file = fs::File::open(path)?;
		let decoder = flate2::read::GzDecoder::new(file);
		let mut archive = tar::Archive::new(decoder);
		let mut out = Vec::new();
		for entry in archive.entries()? {
			let mut entry = entry?;
			if entry.header().entry_type().is_file() && native(&entry.path()?.to_string_lossy()) {
				let mut data = Vec::new();
				entry.read_to_end(&mut data)?;
				let compressed = deflated_size(&data)?;
				out.push((
					format!(
						"{}/{}",
						path.file_name().unwrap().to_string_lossy(),
						entry.path()?.to_string_lossy()
					),
					data.len() as u64,
					compressed,
				));
			}
		}
		return Ok(out);
	}
	if native(&path.to_string_lossy()) {
		let data = fs::read(path)?;
		return Ok(vec![(
			path.file_name().unwrap().to_string_lossy().into_owned(),
			data.len() as u64,
			deflated_size(&data)?,
		)]);
	}
	Ok(Vec::new())
}

fn deflated_size(data: &[u8]) -> Result<u64> {
	let mut out = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
	out.write_all(data)?;
	Ok(out.finish()?.len() as u64)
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
	ensure!(
		parse_semver(version).is_some(),
		"unsupported version {version:?}, expected X.Y.Z or X.Y.Z-(alpha|beta|rc).N"
	);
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
	println!("## API changes since {since}");
	let old_targets = previous["api"]["targets"].as_array().cloned().unwrap_or_default();
	let new_targets = current["api"]["targets"].as_array().cloned().unwrap_or_default();
	let lost = old_targets
		.iter()
		.filter(|t| !new_targets.contains(t))
		.filter_map(Value::as_str)
		.collect::<Vec<_>>();
	let gained = new_targets
		.iter()
		.filter(|t| !old_targets.contains(t))
		.filter_map(Value::as_str)
		.collect::<Vec<_>>();
	if !lost.is_empty() || !gained.is_empty() {
		println!("\n### Targets\n");
		for target in &lost {
			println!("- Removed `{target}`");
		}
		for target in &gained {
			println!("- Added `{target}`");
		}
	}
	for (label, values) in [("Removed", &removed), ("Changed", &changed), ("Added", &added)] {
		if !values.is_empty() {
			println!(
				"\n### {label}\n\n{}",
				values.iter().map(|x| format!("- {x}")).collect::<Vec<_>>().join("\n")
			);
		}
	}
	let renames = binding_renames(&previous, &current);
	if !renames.is_empty() {
		println!(
			"\n### Renamed\n\n{}",
			renames.iter().map(|x| format!("- {x}")).collect::<Vec<_>>().join("\n")
		);
	}
	if added.is_empty()
		&& removed.is_empty()
		&& changed.is_empty()
		&& renames.is_empty()
		&& lost.is_empty()
		&& gained.is_empty()
	{
		println!("\nNone.");
	}
	Ok(())
}

fn binding_renames(old: &Value, new: &Value) -> Vec<String> {
	let (Some(before), Some(after)) = (
		old.get("names").and_then(Value::as_object),
		new.get("names").and_then(Value::as_object),
	) else {
		return Vec::new();
	};
	let mut out = Vec::new();
	for (language, old_names) in before {
		let Some(old_names) = old_names.as_object() else {
			continue;
		};
		let Some(new_names) = after.get(language).and_then(Value::as_object) else {
			continue;
		};
		let shared = old_names
			.keys()
			.filter(|key| new_names.contains_key(*key))
			.collect::<Vec<_>>();
		let aliases = old_names
			.iter()
			.filter(|(key, _)| new_names.contains_key(*key))
			.chain(new_names.iter())
			.chain(new_names.iter())
			.filter(|(key, _)| key.starts_with("error ") && key.contains(" / as "))
			.filter_map(|(key, value)| {
				value
					.as_str()
					.map(|value| (key.split_once(" / as ").map_or(key.as_str(), |(base, _)| base), value))
			})
			.collect::<std::collections::BTreeSet<_>>();
		for key in shared {
			let Some(old_name) = old_names.get(key).and_then(Value::as_str) else {
				continue;
			};
			let Some(new_name) = new_names.get(key).and_then(Value::as_str) else {
				continue;
			};
			if old_name == new_name || aliases.contains(&(key.as_str(), old_name)) {
				continue;
			}
			let (owner, suffix) = key
				.split_once(" / ")
				.map_or((key.as_str(), ""), |(owner, suffix)| (owner, suffix));
			let Some((kind, path)) = owner.split_once(' ') else {
				continue;
			};
			let mut item = if kind == "error" {
				format!("exception class for {}", code(path))
			} else {
				format!("{kind} {}", code(path))
			};
			let suffix = if suffix == "omitted " {
				"overload with all Rust parameters".to_owned()
			} else if let Some(indices) = suffix.strip_prefix("omitted ") {
				format!("overload omitting Rust parameter indices {indices} (zero-based)")
			} else if suffix.is_empty() {
				String::new()
			} else {
				suffix.split(" / ").map(member).collect::<Vec<_>>().join(" / ")
			};
			if !suffix.is_empty() {
				item.push_str(" / ");
				item.push_str(&suffix);
			}
			out.push(format!(
				"{language} {item} from {} to {}",
				code(old_name),
				code(new_name)
			));
		}
	}
	out
}

fn code(spelling: &str) -> String {
	if spelling.contains('`') {
		format!("`` {spelling} ``")
	} else {
		format!("`{spelling}`")
	}
}

fn member(part: &str) -> String {
	let Some((kind, name)) = part.split_once(' ') else {
		return part.to_owned();
	};
	if matches!(kind, "as" | "field" | "variant" | "member") {
		format!("{kind} {}", code(name))
	} else {
		part.to_owned()
	}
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
				let mut result: serde_json::Map<String, Value> = object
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
						)
					})
					.map(|(key, value)| (key.clone(), resolve(value, targets, names)))
					.collect();
				if let Some(field) = result.get_mut("Field").and_then(Value::as_object_mut) {
					field.remove("read");
					field.remove("unfrozen");
					field.remove("copy");
				}
				if let Some(opaque) = result.get_mut("opaque").and_then(Value::as_object_mut)
					&& opaque.get("size").and_then(Value::as_u64).is_some_and(|size| size > 8)
				{
					opaque.remove("dense");
				}
				Value::Object(result)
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

#[cfg(test)]
mod test;
