//! What a release's packages weigh, against what their registry takes.

use std::fmt::Write as _;
use std::io::{Read, Write as _};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use anyhow::{Context, Result, bail, ensure};
use regex::Regex;

#[cfg(test)]
mod test;

const MIB: u64 = 1 << 20;

/// A native library's name, or one a package compresses it under.
static NATIVE_LIBRARY: LazyLock<Regex> =
	LazyLock::new(|| Regex::new(r"\.(so(\.[0-9]+)*|dylib|dll|pyd|lib|a|wasm|node)(\.xz)?$").expect("a valid pattern"));

/// A registry or host, by the most it takes of one file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Registry {
	/// A release asset of up to 2 GiB.
	Github,
	/// A module zip, and its files unpacked, of up to 500 MiB each.
	Go,
	/// A publish body of up to 256 MiB, which carries the tarball in base64, so a tarball of up to
	/// three quarters of that.
	Npm,
	/// A file of up to 100 MiB, unless the project asks for more.
	Pypi,
}

impl std::str::FromStr for Registry {
	type Err = anyhow::Error;

	fn from_str(name: &str) -> Result<Self> {
		Ok(match name {
			"github" => Self::Github,
			"go" => Self::Go,
			"npm" => Self::Npm,
			"pypi" => Self::Pypi,
			_ => bail!("unknown registry {name}, expected github, go, npm or pypi"),
		})
	}
}

impl Registry {
	fn name(self) -> &'static str {
		match self {
			Self::Github => "github",
			Self::Go => "go",
			Self::Npm => "npm",
			Self::Pypi => "pypi",
		}
	}

	fn limit(self) -> u64 {
		match self {
			Self::Github => 2048 * MIB,
			Self::Go => 500 * MIB,
			Self::Npm => 192 * MIB,
			Self::Pypi => 100 * MIB,
		}
	}
}

struct Package {
	name: String,
	packed: u64,
	unpacked: u64,
}

struct Library {
	name: String,
	raw: u64,
	compressed: u64,
}

/// What [`report`] found.
#[derive(Debug)]
pub struct Report {
	/// The Markdown tables, to print whether or not a package is over.
	pub table: String,
	/// Each package over the threshold.
	pub over: Vec<String>,
}

/// Tables of each package in `paths`, a file or a directory counted whole, packed and unpacked,
/// with their total, and each native library they hold, raw and compressed; and the packages over
/// `percent` percent of the registry's limit.
pub fn report(title: &str, registry: Option<Registry>, percent: u64, paths: &[PathBuf]) -> Result<Report> {
	ensure!(
		(1..=100).contains(&percent),
		"the size limit percentage must be between 1 and 100"
	);
	ensure!(!paths.is_empty(), "{title}: no package to report the size of");
	let (mut packages, mut libraries) = (Vec::new(), Vec::new());
	for path in paths {
		packages.push(measure(path, registry, &mut libraries)?);
	}
	let mut table = format!("### {title}\n\n");
	if let Some(registry) = registry {
		let unpacked = if registry == Registry::Go {
			", packed and unpacked"
		} else {
			""
		};
		let (name, limit) = (registry.name(), mib(registry.limit()));
		write!(table, "Each against {name}'s limit of {limit}{unpacked}.\n\n")?;
	}
	let share = |header| if registry.is_some() { header } else { "" };
	writeln!(table, "| Package | Size | Unpacked |{}", share(" Share of cap |"))?;
	writeln!(table, "| --- | ---: | ---: |{}", share(" ---: |"))?;
	let mut over = Vec::new();
	for Package { name, packed, unpacked } in &packages {
		write!(table, "| `{name}` | {} | {} |", mib(*packed), mib(*unpacked))?;
		if let Some(registry) = registry {
			let used = if registry == Registry::Go {
				*packed.max(unpacked)
			} else {
				*packed
			};
			let limit = registry.limit();
			let share = format!("{:.2}%", used as f64 / limit as f64 * 100.0);
			write!(table, " {share} |")?;
			if used * 100 > limit * percent {
				over.push(format!(
					"{name} is {used} bytes{}, {share} of {}'s {} cap, over the {percent}% threshold of {} bytes",
					if used > *packed { " unpacked" } else { "" },
					registry.name(),
					mib(limit),
					limit * percent / 100
				));
			}
		}
		table.push('\n');
	}
	if packages.len() > 1 {
		let packed = mib(packages.iter().map(|package| package.packed).sum());
		let unpacked = mib(packages.iter().map(|package| package.unpacked).sum());
		writeln!(table, "| **Total** | **{packed}** | **{unpacked}** |{}", share(" |"))?;
	}
	if !libraries.is_empty() {
		table += "\n| Native library | Raw | Compressed |\n| --- | ---: | ---: |\n";
		for Library { name, raw, compressed } in libraries {
			writeln!(table, "| `{name}` | {} | {} |", mib(raw), mib(compressed))?;
		}
	}
	// A blank line, so a summary's next table starts a paragraph of its own.
	table.push('\n');
	Ok(Report { table, over })
}

fn mib(size: u64) -> String {
	format!("{:.2} MiB", size as f64 / MIB as f64)
}

fn measure(path: &Path, registry: Option<Registry>, libraries: &mut Vec<Library>) -> Result<Package> {
	let file = path
		.file_name()
		.with_context(|| format!("{} has no name", path.display()))?;
	let name = file.to_string_lossy().into_owned();
	if path.is_dir() {
		let mut files = Vec::new();
		walk(path, &name, &mut files)?;
		files.sort();
		let mut size = 0;
		for (file, name) in files {
			size += file.metadata()?.len();
			read(&file, &name, libraries)?;
		}
		return Ok(Package {
			name,
			packed: size,
			unpacked: size,
		});
	}
	ensure!(path.is_file(), "{} is no package to report the size of", path.display());
	let packed = path.metadata()?.len();
	let Contents { unpacked, first } = read(path, &name, libraries)?;
	let name = match (registry, first) {
		(Some(Registry::Go), Some(first)) => module(&first)?,
		_ => name,
	};
	Ok(Package { name, packed, unpacked })
}

/// The `<module>@<version>` a file of a module zip, `<module>@<version>/<path>`, is under.
fn module(entry: &str) -> Result<String> {
	let found = (entry.split_once('@'))
		.and_then(|(module, rest)| Some((module, rest.split_once('/')?.0)))
		.filter(|(module, version)| !module.is_empty() && version.len() > 1 && version.starts_with('v'));
	let (module, version) = found.with_context(|| format!("{entry} is in no module's zip"))?;
	Ok(format!("{module}@{version}"))
}

fn walk(dir: &Path, prefix: &str, files: &mut Vec<(PathBuf, String)>) -> Result<()> {
	for entry in std::fs::read_dir(dir)? {
		let entry = entry?;
		let (path, name) = (
			entry.path(),
			format!("{prefix}/{}", entry.file_name().to_string_lossy()),
		);
		if path.is_dir() {
			walk(&path, &name, files)?;
		} else if path.is_file() {
			files.push((path, name));
		}
	}
	Ok(())
}

struct Contents {
	/// The bytes of the files an archive holds, or of the file itself where it is none.
	unpacked: u64,
	/// A ZIP's first entry.
	first: Option<String>,
}

/// Read what a package file holds, adding each native library it is or holds, as `name`: its bytes,
/// and its bytes compressed, as a ZIP stores it, or else deflated alone, as a gzipped tarball
/// nearly does.
fn read(path: &Path, name: &str, libraries: &mut Vec<Library>) -> Result<Contents> {
	let ends = |suffixes: &[&str]| suffixes.iter().any(|suffix| name.ends_with(suffix));
	let (mut unpacked, mut first) = (0, None);
	if ends(&[".zip", ".jar", ".aar", ".whl"]) {
		let mut zip = zip::ZipArchive::new(std::fs::File::open(path)?).with_context(|| path.display().to_string())?;
		for index in 0..zip.len() {
			let entry = zip.by_index_raw(index)?;
			unpacked += entry.size();
			first.get_or_insert_with(|| entry.name().to_owned());
			if NATIVE_LIBRARY.is_match(entry.name()) {
				libraries.push(Library {
					name: format!("{name}/{}", entry.name()),
					raw: entry.size(),
					compressed: entry.compressed_size(),
				});
			}
		}
	} else if ends(&[".tgz", ".tar.gz"]) {
		let mut tar = tar::Archive::new(flate2::read::MultiGzDecoder::new(std::fs::File::open(path)?));
		for entry in tar.entries().with_context(|| path.display().to_string())? {
			let mut entry = entry?;
			if !entry.header().entry_type().is_file() {
				continue;
			}
			unpacked += entry.size();
			let member = String::from_utf8_lossy(&entry.path_bytes()).into_owned();
			if NATIVE_LIBRARY.is_match(&member) {
				let mut data = Vec::new();
				entry.read_to_end(&mut data)?;
				libraries.push(Library {
					name: format!("{name}/{member}"),
					raw: entry.size(),
					compressed: deflated(&data)?,
				});
			}
		}
	} else {
		unpacked = path.metadata()?.len();
		if NATIVE_LIBRARY.is_match(name) {
			libraries.push(Library {
				name: name.to_owned(),
				raw: unpacked,
				compressed: deflated(&std::fs::read(path)?)?,
			});
		}
	}
	Ok(Contents { unpacked, first })
}

fn deflated(data: &[u8]) -> Result<u64> {
	let mut encoder = flate2::write::ZlibEncoder::new(std::io::sink(), flate2::Compression::new(6));
	encoder.write_all(data)?;
	encoder.try_finish()?;
	Ok(encoder.total_out())
}
