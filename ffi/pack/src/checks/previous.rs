//! The releases a version follows and must not break.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::facts::Facts;
use super::output;

#[cfg(test)]
mod test;

/// A Cargo version's precedence: a prerelease sorts before its release.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Version {
	parts: [u64; 3],
	stage: Stage,
	number: u64,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Stage {
	Alpha,
	Beta,
	Rc,
	Release,
}

impl Version {
	/// Read `X.Y.Z` or `X.Y.Z-(alpha|beta|rc).N`, and nothing else Cargo allows.
	fn parse(version: &str) -> Option<Self> {
		let number = |text: &str| {
			let plain = text.bytes().all(|byte| byte.is_ascii_digit()) && (text == "0" || !text.starts_with('0'));
			text.parse().ok().filter(|_| plain)
		};
		let (base, prerelease) = match version.split_once('-') {
			Some((base, prerelease)) => (base, Some(prerelease)),
			None => (version, None),
		};
		let parts: Vec<_> = base.split('.').map(number).collect::<Option<_>>()?;
		let (stage, number) = match prerelease.map(|prerelease| prerelease.split_once('.')) {
			None => (Stage::Release, 0),
			Some(Some(("alpha", n))) => (Stage::Alpha, number(n)?),
			Some(Some(("beta", n))) => (Stage::Beta, number(n)?),
			Some(Some(("rc", n))) => (Stage::Rc, number(n)?),
			Some(_) => return None,
		};
		Some(Self {
			parts: parts.try_into().ok()?,
			stage,
			number,
		})
	}

	/// Whether Cargo resolves a requirement on `self` to `new`, so `new` may not break it.
	///
	/// The leftmost nonzero part is the breaking one; a prerelease promises nothing.
	fn compatible(self, new: Self) -> bool {
		let breaking = (self.parts.iter().zip(new.parts)).find(|&(&old, new)| old != 0 || new != 0);
		self.stage == Stage::Release && new.stage == Stage::Release && breaking.is_none_or(|(&old, new)| old == new)
	}
}

/// The releases a version answers to among `tags`, each `<name>-v<version>`: the newest below it,
/// which its changelog follows, and the newest below it Cargo treats as compatible, whose API it
/// must not break, past any prerelease between them.
fn earlier(name: &str, version: &str, tags: &[String]) -> Result<[Option<String>; 2]> {
	let prefix = format!("{name}-v");
	let mut released: Vec<_> = (tags.iter())
		.filter_map(|tag| tag.strip_prefix(&prefix))
		.filter_map(|text| Some((Version::parse(text)?, text)))
		.collect();
	if released.is_empty() {
		return Ok([None, None]);
	}
	let current = Version::parse(version)
		.with_context(|| format!("version {version} is not X.Y.Z or X.Y.Z-(alpha|beta|rc).N"))?;
	released.retain(|&(release, _)| release < current);
	let newest = |found: Option<&(Version, &str)>| found.map(|(_, text)| text.to_string());
	Ok([
		newest(released.iter().max()),
		newest(
			(released.iter())
				.filter(|(release, _)| release.compatible(current))
				.max(),
		),
	])
}

#[derive(Deserialize)]
struct Release {
	tag_name: String,
	draft: bool,
}

/// Fetch the api.json of each release the version at `manifest` answers to, as
/// `<out>/previous/api.json` and `<out>/baseline/api.json`, and return their versions as GitHub
/// outputs, each empty for none.
pub fn fetch(manifest: &Path, repo: &str, out: &Path) -> Result<String> {
	let facts = Facts::read(manifest)?;
	let pages = output(Command::new("gh").args(["api", "--paginate", "--slurp", &format!("repos/{repo}/releases")]))?;
	let pages: Vec<Vec<Release>> = serde_json::from_slice(&pages).context("GitHub's releases")?;
	let tags: Vec<_> = (pages.into_iter().flatten())
		.filter(|release| !release.draft)
		.map(|release| release.tag_name)
		.collect();
	let mut outputs = String::new();
	for (role, version) in (["previous", "baseline"].into_iter()).zip(earlier(&facts.name, &facts.version, &tags)?) {
		if let Some(version) = &version {
			let dir = out.join(role);
			std::fs::create_dir_all(&dir)?;
			let tag = format!("{}-v{version}", facts.name);
			let fetched = Command::new("gh")
				.args([
					"release",
					"download",
					&tag,
					"--repo",
					repo,
					"--pattern",
					"api.json",
					"--clobber",
					"--dir",
				])
				.arg(&dir)
				.output()
				.context("running gh")?;
			ensure!(
				fetched.status.success() && dir.join("api.json").exists(),
				"release {tag} has no api.json asset, which this release's API is checked against: attach the api.json \
				 an export of {tag} writes\n{}",
				String::from_utf8_lossy(&fetched.stderr)
			);
		}
		outputs += &format!("{role}={}\n", version.unwrap_or_default());
	}
	Ok(outputs)
}
