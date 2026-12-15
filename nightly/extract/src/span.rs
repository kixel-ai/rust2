//! Spans between the compiler's and the API's: each compiler span the API holds by its
//! handle, which writes as its file and offsets, and each span read from a file loaded from
//! it, which a later session does on any host whose checkout holds it as it was.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use rust2_ir::SourceSpan;
use rust2_ir::ir::Api;
use rust2_ir::span::Location;
use rustc_data_structures::fx::FxHashMap;
use rustc_span::source_map::SourceMap;
use rustc_span::{BytePos, DUMMY_SP, FileName, RealFileName, RemapPathScopeComponents, SourceFile, Span};

/// The session's spans as the API holds them: the session's source map, the roots api.json
/// names files relative to, the files its reads loaded, and each compiler span the API
/// holds, by its handle.
pub(crate) struct Spans<'a> {
	source_map: &'a SourceMap,
	roots: &'a [PathBuf],
	/// Each of `roots` resolved, as the working directory a relative path joins is, which
	/// cargo's spelling of a root need not be, as `/tmp` is `/private/tmp` on macOS. On
	/// Windows it is spelled as rustc names files, without `canonicalize`'s verbatim prefix.
	resolved: Vec<PathBuf>,
	/// The root mbx's workspace placeholder stands for: its session's, which may hold the
	/// workspace, else the workspace's own.
	mbx_root: Option<PathBuf>,
	files: RefCell<HashMap<PathBuf, Option<Arc<SourceFile>>>>,
	/// A merge of 15 targets reads about 75,000 spans. Cache directory lookups so
	/// another host's checkout costs one look at its first missing directory.
	dirs: RefCell<HashMap<PathBuf, bool>>,
	/// The handle of each compiler span the API holds, and the span of each handle.
	handles: RefCell<FxHashMap<Span, SourceSpan>>,
	spans: RefCell<FxHashMap<SourceSpan, Span>>,
	/// What each span read from a file resolved to.
	read: RefCell<FxHashMap<SourceSpan, SourceSpan>>,
}

impl<'a> Spans<'a> {
	/// Spans in `source_map`, relative to `roots`.
	pub(crate) fn new(source_map: &'a SourceMap, roots: &'a [PathBuf]) -> Self {
		let resolved = roots
			.iter()
			.map(|root| std::fs::canonicalize(root).map_or_else(|_| root.clone(), |real| rust2_ir::plain(&real)))
			.collect();
		let mbx_root = std::env::var_os("MBX_WORKSPACE_ROOT")
			.filter(|root| !root.is_empty())
			.map(PathBuf::from)
			.or_else(|| roots.first().cloned());
		Self {
			source_map,
			roots,
			resolved,
			mbx_root,
			files: Default::default(),
			dirs: Default::default(),
			handles: Default::default(),
			spans: Default::default(),
			read: Default::default(),
		}
	}

	/// The API's handle on `span`, which reports it as the compiler would, and writes where
	/// its call site is.
	pub(crate) fn source(&self, span: Span) -> SourceSpan {
		if span.is_dummy() {
			return SourceSpan::DUMMY;
		}
		if let Some(&handle) = self.handles.borrow().get(&span) {
			return handle;
		}
		let handle = SourceSpan::fresh(self.locate(span));
		self.handles.borrow_mut().insert(span, handle);
		self.spans.borrow_mut().insert(handle, span);
		handle
	}

	/// Every handle the compiler can resolve, including spans without a file.
	pub(crate) fn handles(&self) -> Vec<SourceSpan> {
		self.spans.borrow().keys().copied().collect()
	}

	/// The compiler span `span` stands for: its own, once [`Self::source`] or
	/// [`Self::resolve`] made it, else none.
	pub(crate) fn span(&self, span: SourceSpan) -> Span {
		self.spans.borrow().get(&span).copied().unwrap_or(DUMMY_SP)
	}

	/// `api` with each span read from a file loaded from it, or none where its file is not on
	/// this host as it was.
	pub(crate) fn resolve(&self, api: &mut Api) {
		for span in api.spans_mut() {
			if self.spans.borrow().contains_key(span) {
				continue;
			}
			let read = *span;
			if let Some(&resolved) = self.read.borrow().get(&read) {
				*span = resolved;
				continue;
			}
			let loaded = read.location().and_then(|at| self.loaded(at));
			*span = loaded.map_or(SourceSpan::DUMMY, |loaded| self.source(loaded));
			self.read.borrow_mut().insert(read, *span);
		}
	}

	/// Where `span`'s call site is, as api.json names it, if in a file it can name.
	fn locate(&self, span: Span) -> Option<Location> {
		let span = span.source_callsite();
		let file = self.source_map.lookup_source_file(span.lo());
		let FileName::Real(real) = &file.name else {
			return None;
		};
		let path = local(&file, real, self)?;
		let (root, path) = match relative(&path, self) {
			Some((root, path)) => (Some(root), path),
			None => (None, path),
		};
		Some(Location {
			root,
			file: path,
			lo: (span.lo() - file.start_pos).0,
			hi: (span.hi() - file.start_pos).0,
			len: (file.end_position() - file.start_pos).0,
		})
	}

	/// The span at `at` in its file, loaded, if it is on this host as it was.
	fn loaded(&self, at: Location) -> Option<Span> {
		// One under the working directory loads by its path from there, as cargo names a
		// workspace crate's files to rustc, so a diagnostic names it as rustc's own do.
		let dir = self.source_map.working_dir().local_path();
		let under_dir = |path: &Path| Some(dir.and_then(|dir| path.strip_prefix(dir).ok())?.to_path_buf());
		let path = match at.root {
			Some(root) => {
				let (root, resolved) = (self.roots.get(root)?, self.resolved.get(root)?);
				let path = root.join(&at.file);
				under_dir(&path)
					.or_else(|| under_dir(&resolved.join(&at.file)))
					.unwrap_or(path)
			}
			None => under_dir(&at.file).unwrap_or(at.file),
		};
		match self.load(path) {
			Some(file) if (file.end_position() - file.start_pos).0 == at.len && at.hi <= at.len => Some(
				Span::with_root_ctxt(file.start_pos + BytePos(at.lo), file.start_pos + BytePos(at.hi)),
			),
			// Its file is not on this host, or not as it was.
			_ => None,
		}
	}

	/// The file at `path`, loaded on its first look.
	pub(crate) fn load(&self, path: PathBuf) -> Option<Arc<SourceFile>> {
		if let Some(file) = self.files.borrow().get(&path) {
			return file.clone();
		}
		let file = match path.parent().is_none_or(|dir| self.dir(dir)) {
			true => self.source_map.load_file(&path).ok(),
			false => None,
		};
		self.files.borrow_mut().insert(path, file.clone());
		file
	}

	/// Point a diagnostic at the local copy of an imported source file whose name a cache
	/// remapped.
	pub(crate) fn diagnostic(&self, span: Span) -> Span {
		if span.is_dummy() {
			return span;
		}
		// Moving an imported expansion into a local file prevents rustc from picking
		// its call site. Recover the invocation before moving the expansion itself.
		let callsite = span.source_callsite();
		if let Some(local) = self.local_diagnostic(callsite) {
			return local;
		}
		if callsite == span {
			return span;
		}
		match self.local_diagnostic(span) {
			Some(local) if callsite.is_dummy() => local,
			Some(_) => callsite,
			None => span,
		}
	}

	fn local_diagnostic(&self, span: Span) -> Option<Span> {
		if span.is_dummy() {
			return None;
		}
		let imported = self.source_map.lookup_source_file(span.lo());
		if let FileName::Real(real) = &imported.name
			&& real.local_path().is_none()
			&& span.hi() <= imported.end_position()
			&& let Some(path) = self.unmapped(real.path(RemapPathScopeComponents::DIAGNOSTICS))
			&& let Some(local) = self.load(path)
			// A stale checkout can have a file of the same length with different text.
			&& local.src_hash == imported.src_hash
		{
			let at = |pos| local.start_pos + (pos - imported.start_pos);
			return Some(Span::new(at(span.lo()), at(span.hi()), span.ctxt(), span.parent()));
		}
		None
	}

	/// Undo a compiler cache's remap of a crate's sources against this host's root: mbx's
	/// `${workspace}` placeholder for the build session's root, or the `.` that vango-shim and
	/// vango remap the working directory of a workspace member's compile to, which cargo runs
	/// from the workspace's root.
	fn unmapped(&self, path: &Path) -> Option<PathBuf> {
		if let Ok(rest) = path.strip_prefix("${workspace}") {
			return Some(self.mbx_root.as_ref()?.join(rest));
		}
		if path.is_relative() {
			let rest: PathBuf = path
				.components()
				.skip_while(|part| part == &Component::CurDir)
				.collect();
			return Some(self.roots.first()?.join(rest));
		}
		None
	}

	/// Whether the directory `dir` is on this host, looked for only below a parent that is.
	/// The empty one, a relative path's last parent, is the working directory.
	fn dir(&self, dir: &Path) -> bool {
		if dir.as_os_str().is_empty() {
			return true;
		}
		if let Some(&found) = self.dirs.borrow().get(dir) {
			return found;
		}
		let found = dir.parent().is_none_or(|parent| self.dir(parent)) && dir.is_dir();
		self.dirs.borrow_mut().insert(dir.to_path_buf(), found);
		found
	}
}

/// `path` relative to the first of the roots it is in, by either spelling of it.
fn relative(path: &Path, spans: &Spans<'_>) -> Option<(usize, PathBuf)> {
	let roots = spans.roots.iter().zip(&spans.resolved);
	roots.enumerate().find_map(|(i, (root, resolved))| {
		let rest = path.strip_prefix(root).or_else(|_| path.strip_prefix(resolved)).ok()?;
		let parts: Option<Vec<&str>> = rest.components().map(|c| c.as_os_str().to_str()).collect();
		Some((i, PathBuf::from(parts?.join("/"))))
	})
}

/// Where `real` is on this host, absolute: its local path, against the working directory
/// if relative, or for a file from another crate's metadata, which keeps only the remapped
/// name, that name with its cache's remap undone ([`Spans::unmapped`]), if this host holds
/// it as it was: a remap of the caller's own need not stand for the root a cache's does.
fn local(file: &SourceFile, real: &RealFileName, spans: &Spans<'_>) -> Option<PathBuf> {
	let Some(path) = real.local_path() else {
		let (_, remapped) = real.embeddable_name(RemapPathScopeComponents::DIAGNOSTICS);
		let path = spans.unmapped(remapped)?;
		return (spans.load(path.clone())?.src_hash == file.src_hash).then_some(path);
	};
	match spans.source_map.working_dir().local_path() {
		Some(dir) if path.is_relative() => Some(dir.join(path)),
		_ => Some(path.to_path_buf()),
	}
}

#[cfg(test)]
mod tests {
	/// A staged span's file loads relative to the working directory, whose path's last
	/// parent is empty, as well as absolute, and not from another host's checkout.
	#[test]
	fn spans_load_files_on_this_host() {
		use std::path::PathBuf;
		use std::sync::Arc;

		use rustc_span::source_map::{FilePathMapping, SourceMap};

		use super::Spans;

		rustc_span::create_default_session_globals_then(|| {
			let map = SourceMap::new(FilePathMapping::empty());
			let spans = Spans::new(&map, &[]);
			let load = |path: &str| spans.load(PathBuf::from(path));
			let own = load("src/span.rs").unwrap();
			assert!(own.end_position() > own.start_pos);
			assert!(load(concat!(env!("CARGO_MANIFEST_DIR"), "/src/span.rs")).is_some());
			assert!(load("/rust2-ffi-elsewhere/src/lib.rs").is_none());
			// Twice, the second from what the first found.
			assert!(Arc::ptr_eq(&load("src/span.rs").unwrap(), &own));
		});
	}
}
