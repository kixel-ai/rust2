//! How rustc picks and finds its linker, shared by both build tools.

use std::{
	env,
	ffi::{OsStr, OsString},
	io,
	path::{Path, PathBuf},
};

/// The linker rustc runs for a target when no `-C linker` names one, for the targets whose default the
/// build tools know. Rustc's per-target defaults elsewhere, such as `x86_64-w64-mingw32-gcc` for
/// windows-gnu or `rust-lld` for bare-metal targets, are not visible outside rustc.
pub fn default_linker(target: &str) -> Option<&'static str> {
	match target {
		_ if target.ends_with("-windows-msvc") => Some("link.exe"),
		"wasm32-wasip2" => Some("wasm-component-ld"),
		"wasm32-unknown-unknown" | "wasm32-wasip1" | "wasm32-wasip1-threads" => Some("rust-lld"),
		_ if target.contains("-apple-") || target.contains("-linux-gnu") || target.contains("-linux-musl") => {
			Some("cc")
		}
		_ => None,
	}
}

/// The file a program name runs with `first` ahead of `PATH`, as rustc puts its sysroot's tools ahead of
/// `PATH` for the linker. A name with a separator is returned as is.
pub fn which_in(program: &OsStr, first: &[PathBuf]) -> io::Result<PathBuf> {
	let path = Path::new(program);
	if path.components().count() > 1 {
		return Ok(path.to_path_buf());
	}
	let exts: Vec<OsString> = if cfg!(windows) && path.extension().is_none() {
		env::var_os("PATHEXT")
			.map(|exts| env::split_paths(&exts).map(|ext| ext.into_os_string()).collect())
			.unwrap_or_else(|| vec![".exe".into()])
	} else {
		vec![OsString::new()]
	};
	let path_dirs = env::var_os("PATH");
	first
		.iter()
		.cloned()
		.chain(path_dirs.iter().flat_map(env::split_paths))
		.flat_map(|dir| {
			exts.iter().map(move |ext| {
				let mut name = program.to_os_string();
				name.push(ext);
				dir.join(name)
			})
		})
		.find(|candidate| candidate.is_file())
		.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("{} is not on PATH", path.display())))
}

#[cfg(test)]
mod test;
