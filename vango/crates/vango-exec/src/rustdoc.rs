//! The shim as Cargo's `RUSTDOC`: serve JSON and HTML from the cache and run anything else as is.

mod html;
pub use html::Html;

use std::{
	ffi::OsString,
	path::{Path, PathBuf},
	process::ExitCode,
};

use crate::{
	compile, next_on_path, replace,
	rustc::{self, Call, Keying, Tool, Unit},
};

/// Options whose value is the next argument when not joined with `=`.
const VALUED: &[&str] = &[
	"-w",
	"--output-format",
	"--output",
	"-o",
	"--out-dir",
	"--crate-name",
	"--crate-type",
	"-L",
	"--library-path",
	"--cfg",
	"--check-cfg",
	"--extern",
	"--extern-html-root-url",
	"-C",
	"--codegen",
	"-Z",
	"--target",
	"--sysroot",
	"--playground-url",
	"--crate-version",
	"--default-theme",
	"--default-setting",
	"--resource-suffix",
	"--edition",
	"--color",
	"--error-format",
	"--diagnostic-width",
	"--json",
	"-A",
	"--allow",
	"-W",
	"--warn",
	"--force-warn",
	"-D",
	"--deny",
	"-F",
	"--forbid",
	"--cap-lints",
	"--remap-path-prefix",
	"--remap-path-scope",
	"--static-root-path",
	"-r",
	"--input-format",
	"--passes",
	"--plugins",
	"--plugin-path",
	// Refused below, listed so their values are not read as the source.
	"--emit",
	"--merge",
	"--parts-out-dir",
	"--include-parts-dir",
	"--scrape-examples-output-path",
	"--scrape-examples-target-crate",
	"--with-examples",
	"--markdown-css",
	"--html-in-header",
	"--html-before-content",
	"--html-after-content",
	"--markdown-before-content",
	"--markdown-after-content",
	"--markdown-playground-url",
	"-e",
	"--extend-css",
	"--theme",
	"--check-theme",
	"--index-page",
	"--test-args",
	"--test-run-directory",
	"--persist-doctests",
	"--test-runtool",
	"--test-runtool-arg",
	"--test-builder",
	"--test-builder-wrapper",
	"--doctest-build-arg",
	"--merge-doctests",
];

pub fn run(args: Vec<OsString>) -> ExitCode {
	let name = args
		.first()
		.map(Path::new)
		.and_then(Path::file_name)
		.unwrap_or_default();
	let Some(real) = next_on_path(name) else {
		eprintln!("vango-shim: no other {} on PATH", name.display());
		return ExitCode::FAILURE;
	};
	let call = Call {
		programs: vec![real.into_os_string()],
		args: args.into_iter().skip(1).collect(),
	};
	match plan(&call.args) {
		Ok(unit) => compile::cached(&call, &unit),
		Err(_) => replace(compile::command(&call)),
	}
}

/// Plan a Cargo documentation run whose complete outputs the shim can reproduce.
pub fn plan(args: &[OsString]) -> Result<Unit, String> {
	let args = rustc::expand(args)?;
	let mut keyed = Vec::with_capacity(args.len());
	let mut crate_name = None;
	let mut out_dir = None;
	let mut format = None;
	let mut output_args = None;
	let mut unstable = false;
	let mut target = None;
	let mut sysroot = None;
	let mut externs = Vec::new();
	let mut crates = Vec::new();
	let mut args = args.into_iter();
	while let Some(arg) = args.next() {
		let Some((flag, joined)) = VALUED
			.iter()
			.find_map(|flag| rustc::split(&arg, flag).map(|value| (*flag, value.map(str::to_owned))))
		else {
			match arg.as_str() {
				"--test" | "--no-run" | "--scrape-tests" => return Err("runs doctests".into()),
				"--show-coverage" | "--check" => return Err("writes no documentation".into()),
				"-" => return Err("reads stdin".into()),
				"-V" | "-vV" | "--version" | "-h" | "--help" => return Err("not a compile".into()),
				"--document-private-items" | "-v" | "--verbose" => {}
				_ if arg.starts_with('-') => unstable = true,
				_ => {}
			}
			keyed.push((Keying::Located, arg));
			continue;
		};
		let value = match &joined {
			Some(value) => value.clone(),
			None => args.next().ok_or(format!("{flag} needs a value"))?,
		};
		match flag {
			"--crate-name" => crate_name = Some(value.clone()),
			"-o" | "--out-dir" | "--output" => {
				if out_dir.is_some() {
					return Err("multiple outputs".into());
				}
				output_args = Some(keyed.len()..keyed.len() + if joined.is_some() { 1 } else { 2 });
				out_dir = Some(PathBuf::from(&value));
			}
			"-r" | "--input-format" if value != "rust" => return Err("documents markdown".into()),
			"-Z"
			| "--playground-url"
			| "-r"
			| "--input-format"
			| "--resource-suffix"
			| "--static-root-path"
			| "--extern-html-root-url"
			| "--remap-path-scope"
			| "--passes"
			| "--plugins"
			| "--plugin-path" => unstable = true,
			"-w" | "--output-format" => format = Some(value.clone()),
			"--target" => target = Some(value.clone()),
			"--sysroot" => sysroot = Some(PathBuf::from(&value)),
			"--extern" => {
				if let Some((_, path)) = value.split_once('=') {
					externs.push(PathBuf::from(path));
				}
			}
			"-L" | "--library-path" => {
				if let Some(("dependency" | "crate", dir)) = value.split_once('=') {
					crates.push(PathBuf::from(dir));
				}
			}

			"--emit" => return Err("chooses its outputs".into()),
			"--merge" | "--parts-out-dir" | "--include-parts-dir" => return Err("merges cross-crate parts".into()),
			flag if flag.starts_with("--scrape-examples") || flag == "--with-examples" => {
				return Err("scrapes examples".into());
			}
			flag if flag.starts_with("--test") || flag == "--persist-doctests" || flag.contains("doctest") => {
				return Err("runs doctests".into());
			}
			"--markdown-css"
			| "--html-in-header"
			| "--html-before-content"
			| "--html-after-content"
			| "--markdown-before-content"
			| "--markdown-after-content"
			| "--markdown-playground-url"
			| "-e"
			| "--extend-css"
			| "--theme"
			| "--check-theme"
			| "--index-page" => return Err("reads HTML resources".into()),
			_ => {}
		}
		match joined {
			Some(_) => keyed.push((Keying::Located, arg)),
			None => keyed.extend([(Keying::Located, arg), (Keying::Located, value)]),
		}
	}
	let stem = crate_name.ok_or("names no crate")?;
	let out_dir = out_dir.ok_or("names no output directory")?;
	let tool = match format.as_deref() {
		Some("json") => Tool::RustdocJson,
		None if !unstable
			&& std::env::var_os("RUSTC_BOOTSTRAP").is_none()
			&& out_dir.file_name().is_some_and(|name| name == "doc")
			&& stem.chars().all(|c| c.is_alphanumeric() || c == '_')
			&& !stem.is_empty() =>
		{
			keyed.drain(output_args.expect("parsed output"));
			Tool::RustdocHtml
		}
		_ => return Err("custom rustdoc mode".into()),
	};
	Ok(Unit {
		tool,
		args: keyed,
		out_dir,
		stem,
		target,
		sysroot,
		link: None,
		proc_macro: false,
		externs,
		statics: Vec::new(),
		incremental: None,
		crates,
		// Documentation is stored with path tokens instead, so it keeps the paths stock rustdoc writes.
		remap_cwd: false,
		rpath: false,
	})
}

#[cfg(test)]
mod test;
