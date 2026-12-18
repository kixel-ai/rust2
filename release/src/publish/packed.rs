//! Cargo registry publish protocol for an already verified package.

use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::github::{agent, response};
use crate::workspace::{self, Crate};
use crate::{archive, index};

pub(super) struct Packed {
	bytes: Vec<u8>,
	metadata: Vec<u8>,
}

impl Packed {
	pub fn read(path: &Path, krate: &Crate, commit: &str) -> Result<Self> {
		let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
		let dir = tempfile::tempdir()?;
		let root = dir.path();
		archive::unpack(&bytes, &format!("{}-{}", krate.name, krate.version), root)?;
		// Cargo marks explicitly included ignored files dirty. The caller verifies those
		// inputs, and the registry checksum binds every retry to these exact bytes.
		let vcs: Value = serde_json::from_slice(&std::fs::read(root.join(".cargo_vcs_info.json"))?)?;
		ensure!(vcs["git"]["sha1"] == commit, "archive is not from {commit}");
		let manifest = root.join("Cargo.toml");
		let (packages, ..) = workspace::metadata(
			&krate.dir,
			&["--offline".as_ref(), "--manifest-path".as_ref(), manifest.as_os_str()],
		)?;
		let [package] = packages.as_slice() else {
			anyhow::bail!("expected one archived package")
		};
		ensure!(
			package.name == krate.name && package.version == krate.version && package.publish,
			"archive must contain publishable {} {}",
			krate.name,
			krate.version
		);
		let manifest: toml::Table = std::fs::read_to_string(manifest)?.parse()?;
		let fields = &manifest["package"];
		let deps: Vec<_> = package
			.deps
			.iter()
			.map(|d| {
				json!({
					"name": d.package, "explicit_name_in_toml": d.rename, "version_req": d.req,
					"features": d.features, "optional": d.optional, "default_features": d.default_features,
					"target": d.target, "kind": d.kind, "registry": null,
				})
			})
			.collect();
		let mut meta = json!({
			"name": package.name, "vers": package.version, "deps": deps,
			"features": package.features, "links": package.links, "rust_version": package.rust_version,
			"badges": manifest.get("badges").map_or(json!({}), |v| json!(v)),
		});
		for key in ["authors", "categories", "keywords"] {
			meta[key] = fields.get(key).map_or(json!([]), |v| json!(v));
		}
		for key in [
			"description",
			"documentation",
			"homepage",
			"license",
			"license-file",
			"repository",
		] {
			meta[key.replace('-', "_")] = json!(fields.get(key));
		}
		if let Some(readme) = fields.get("readme").and_then(|v| v.as_str()) {
			ensure!(
				Path::new(readme)
					.components()
					.all(|p| matches!(p, std::path::Component::Normal(_) | std::path::Component::CurDir)),
				"readme outside archive"
			);
			meta["readme"] = std::fs::read_to_string(root.join(readme))?.into();
			meta["readme_file"] = readme.into();
		}
		Ok(Self {
			bytes,
			metadata: serde_json::to_vec(&meta)?,
		})
	}

	pub fn verify(&self, entry: &index::Entry) -> Result<()> {
		index::verify(&self.bytes, &entry.cksum)
	}

	pub fn upload(&self, api: &str, token: &str) -> Result<()> {
		let mut body = Vec::new();
		for part in [&self.metadata, &self.bytes] {
			body.extend(u32::try_from(part.len())?.to_le_bytes());
			body.extend_from_slice(part);
		}
		let (status, body) = response(
			agent()
				.put(&format!("{}/api/v1/crates/new", api.trim_end_matches('/')))
				.header("Authorization", token)
				.header("Content-Type", "application/octet-stream")
				.send(body.as_slice()),
			"uploading archive",
		)?;
		ensure!((200..300).contains(&status), "uploading archive: HTTP {status}: {body}");
		let reply: Value = serde_json::from_str(&body)?;
		ensure!(reply.get("errors").is_none(), "uploading archive: {reply}");
		Ok(())
	}
}
