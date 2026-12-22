//! Whether two builds made the same packages, byte for byte, and what differs where they did not.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use anyhow::{Context, Result, ensure};
use regex::Regex;
use sha2::{Digest, Sha256};

#[cfg(test)]
mod test;

/// Each package a build writes, by its path below the build's directory. Everything else there,
/// such as a build's own checks, may differ.
static PACKAGES: LazyLock<Regex> = LazyLock::new(|| {
	Regex::new(
		r"(?x)^(?:
			wheels/[^/]*\.whl
			| sdist/[^/]*\.tar\.gz
			| static/[^/]+/[^/]*\.a
			| go/[^/]*\.a
			| (?:[^/]+/)*@v/(?:list|[^/]*\.(?:zip|mod|info))
			| c/[^/]*\.(?:tar\.gz|zip)
			| (?:default/)?android(?:-symbols)?/[^/]+/[^/]*\.so
			| symbols/[^/]*\.zip
			| (?:default/)?jvm/[^/]+/[^/]+
			| maven/(?:[^/]+/)*[^/]*\.[^/]*
			| (?:std/)?[^/]*\.tgz
			| [^/]*\.cdx\.json
		)$",
	)
	.expect("a valid pattern")
});

/// Fail unless the builds in `first` and `second` hold the same packages with the same bytes,
/// naming each that differs and what differs in it. Returns how many they hold.
pub fn check(first: &Path, second: &Path) -> Result<usize> {
	let (ours, theirs) = (packages(first)?, packages(second)?);
	ensure!(
		!ours.is_empty() && ours.keys().eq(theirs.keys()),
		"the builds hold different packages: {} against {}",
		listed(ours.keys()),
		listed(theirs.keys())
	);
	let mut problems = String::new();
	for ((name, one), two) in ours.iter().zip(theirs.values()) {
		let (one, two) = (std::fs::read(one)?, std::fs::read(two)?);
		if one == two {
			continue;
		}
		let differs = if [".whl", ".zip", ".aar", ".jar"].iter().any(|end| name.ends_with(end)) {
			zips(&one, &two)
		} else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
			tars(&one, &two)
		} else if name.ends_with(".a") {
			archives(&one, &two, "  ")
		} else {
			Ok(String::new())
		};
		// The differing package matters more than why its contents can't be read.
		let differs = differs.unwrap_or_else(|error| format!("  {error:#}\n"));
		write!(problems, "\n{name}\n{}", differs)?;
		problems.truncate(problems.trim_end_matches('\n').len());
	}
	ensure!(problems.is_empty(), "a rebuild made other bytes:{problems}");
	Ok(ours.len())
}

fn packages(root: &Path) -> Result<BTreeMap<String, PathBuf>> {
	let mut found = BTreeMap::new();
	let mut todo = vec![(root.to_owned(), String::new())];
	while let Some((dir, prefix)) = todo.pop() {
		for entry in std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
			let entry = entry?;
			let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
			let path = entry.path();
			if path.is_dir() {
				todo.push((path, name + "/"));
			} else if PACKAGES.is_match(&name) {
				found.insert(name, path);
			}
		}
	}
	Ok(found)
}

fn listed<'a>(names: impl Iterator<Item = &'a String>) -> String {
	let names: Vec<_> = names.map(|name| format!("'{name}'")).collect();
	format!("[{}]", names.join(", "))
}

/// Each name either side holds a different value under, or alone, with both.
fn differing<'a, T: PartialEq>(
	ours: &'a BTreeMap<String, T>,
	theirs: &'a BTreeMap<String, T>,
) -> impl Iterator<Item = (&'a String, Option<&'a T>, Option<&'a T>)> {
	let names: BTreeSet<_> = ours.keys().chain(theirs.keys()).collect();
	(names.into_iter())
		.map(|name| (name, ours.get(name), theirs.get(name)))
		.filter(|(_, one, two)| one != two)
}

/// An archive member: what it holds and its attributes as a reader compares them, with its bytes
/// where they are an object archive worth reading.
#[derive(PartialEq)]
struct Member {
	shown: String,
	archive: Option<Vec<u8>>,
}

/// The members two archives hold differently, each with its content hash and attributes, and where
/// an object archive's own members differ.
fn members(ours: &BTreeMap<String, Member>, theirs: &BTreeMap<String, Member>) -> Result<String> {
	let mut lines = String::new();
	for (name, one, two) in differing(ours, theirs) {
		let shown = |member: Option<&Member>| member.map_or("None".into(), |member| member.shown.clone());
		writeln!(lines, "  {name}: {} against {}", shown(one), shown(two))?;
		if let Some((one, two)) = one
			.and_then(|m| m.archive.as_ref())
			.zip(two.and_then(|m| m.archive.as_ref()))
		{
			lines += &archives(one, two, "    ")?;
		}
	}
	Ok(lines)
}

fn hash(data: &[u8]) -> String {
	let mut text = String::new();
	for byte in Sha256::digest(data) {
		let _ = write!(text, "{byte:02x}");
	}
	text
}

/// The entries two ZIPs hold differently, each with its content hash, time, and external attributes.
fn zips(ours: &[u8], theirs: &[u8]) -> Result<String> {
	fn read(data: &[u8]) -> Result<BTreeMap<String, Member>> {
		let mut zip = zip::ZipArchive::new(Cursor::new(data))?;
		let mut found = BTreeMap::new();
		for index in 0..zip.len() {
			let mut entry = zip.by_index(index)?;
			let mut content = Vec::new();
			entry.read_to_end(&mut content)?;
			let time = entry.last_modified().map_or("None".into(), |time| {
				format!(
					"({}, {}, {}, {}, {}, {})",
					time.year(),
					time.month(),
					time.day(),
					time.hour(),
					time.minute(),
					time.second()
				)
			});
			// The central directory's own field, which `unix_mode` drops the DOS half of.
			let at = usize::try_from(entry.central_header_start())? + 38;
			let attributes: [u8; 4] = data.get(at..at + 4).context("a truncated directory")?.try_into()?;
			let shown = format!("('{}', {time}, {})", hash(&content), u32::from_le_bytes(attributes));
			let archive = entry.name().ends_with(".lib").then_some(content);
			found.insert(entry.name().to_owned(), Member { shown, archive });
		}
		Ok(found)
	}
	members(&read(ours)?, &read(theirs)?)
}

/// The members two gzipped tarballs hold differently, each with its content hash, or a link's
/// target, and its time, mode, and owner.
fn tars(ours: &[u8], theirs: &[u8]) -> Result<String> {
	fn read(data: &[u8]) -> Result<BTreeMap<String, Member>> {
		let mut tar = tar::Archive::new(flate2::read::MultiGzDecoder::new(data));
		let mut found = BTreeMap::new();
		for entry in tar.entries()? {
			let mut entry = entry?;
			let name = String::from_utf8_lossy(&entry.path_bytes())
				.trim_end_matches('/')
				.to_owned();
			let header = entry.header();
			let text = |field: Option<&[u8]>| String::from_utf8_lossy(field.unwrap_or_default()).into_owned();
			let attributes = format!(
				"{}, {}, {}, {}, '{}', '{}'",
				header.mtime()?,
				header.mode()?,
				header.uid()?,
				header.gid()?,
				text(header.username_bytes()),
				text(header.groupname_bytes())
			);
			let mut archive = None;
			let holds = if header.entry_type().is_file() {
				let mut content = Vec::new();
				entry.read_to_end(&mut content)?;
				let digest = hash(&content);
				archive = name.ends_with(".a").then_some(content);
				digest
			} else {
				text(entry.link_name_bytes().as_deref())
			};
			let shown = format!("('{holds}', {attributes})");
			found.insert(name, Member { shown, archive });
		}
		Ok(found)
	}
	members(&read(ours)?, &read(theirs)?)
}

/// A member of an object archive, `ar`'s format, with its header's fields as written.
#[derive(PartialEq)]
struct Object<'a> {
	content: &'a [u8],
	/// Its time, owner, group, and mode.
	fields: [String; 4],
}

/// An object archive's members, its symbol and name tables by their own names.
fn objects(data: &[u8]) -> Result<BTreeMap<String, Object<'_>>> {
	let mut rest = data.strip_prefix(b"!<arch>\n").context("the archive is no archive")?;
	let mut found = BTreeMap::new();
	let mut long_names: &[u8] = &[];
	while let Some((header, body)) = rest.split_at_checked(60) {
		let field = |from: usize, to: usize| String::from_utf8_lossy(&header[from..to]).trim().to_owned();
		let mut name = field(0, 16);
		let fields = [field(16, 28), field(28, 34), field(34, 40), field(40, 48)];
		let size: usize =
			(field(48, 58).parse()).with_context(|| format!("the archive's member {name} has no size"))?;
		let (mut content, after) =
			(body.split_at_checked(size)).with_context(|| format!("the archive's member {name} is truncated"))?;
		// Members start at even offsets, but the last may go unpadded.
		rest = after.get(size % 2..).unwrap_or_default();
		if name == "//" {
			long_names = content;
		} else if let Some(length) = name.strip_prefix("#1/").and_then(|length| length.parse().ok()) {
			// BSD's extended name, in the first bytes of the member's own data.
			let (extended, data) = (content.split_at_checked(length)).context("an archive name is truncated")?;
			name = String::from_utf8_lossy(extended).trim_end_matches('\0').to_owned();
			content = data;
		} else if let Some(first) = name.strip_prefix('/').and_then(|first| first.parse::<usize>().ok()) {
			// COFF terminates long names with NUL, GNU with slash and newline.
			let tail = long_names.get(first..).unwrap_or_default();
			let end = (tail.iter().position(|byte| matches!(byte, 0 | b'\n')))
				.with_context(|| format!("the archive has an unterminated archive name at {first}"))?;
			name = String::from_utf8_lossy(&tail[..end]).trim_end_matches('/').to_owned();
		} else if name != "/" {
			name.truncate(name.trim_end_matches('/').len());
		}
		// A name twice, as an archive may hold, is told apart by its place.
		while found.contains_key(&name) {
			name.push('\'');
		}
		found.insert(name, Object { content, fields });
	}
	Ok(found)
}

/// The members two object archives hold differently, each with where its content first differs.
fn archives(ours: &[u8], theirs: &[u8], indent: &str) -> Result<String> {
	let (ours, theirs) = (objects(ours)?, objects(theirs)?);
	let mut lines = String::new();
	for (name, one, two) in differing(&ours, &theirs) {
		let (Some(one), Some(two)) = (one, two) else {
			let side = if two.is_none() { "first" } else { "second" };
			writeln!(lines, "{indent}{name}: only in the {side}")?;
			continue;
		};
		let at = (one.content.iter().zip(two.content))
			.position(|(a, b)| a != b)
			.unwrap_or(one.content.len().min(two.content.len()));
		let near = |content: &[u8]| {
			let shown = &content[at.saturating_sub(24)..content.len().min(at + 40)];
			format!("b'{}'", shown.escape_ascii())
		};
		let fields = |object: &Object| format!("('{}')", object.fields.join("', '"));
		writeln!(
			lines,
			"{indent}{name}: {} against {} bytes, {} against {}; first differing byte {at}: {} against {}",
			one.content.len(),
			two.content.len(),
			fields(one),
			fields(two),
			near(one.content),
			near(two.content)
		)?;
	}
	Ok(lines)
}
