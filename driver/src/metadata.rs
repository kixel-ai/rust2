//! Incremental metadata that names stale sources, which rustc would reuse.
//!
//! rustc copies the last session's metadata when the queries it encoded are unchanged, but
//! encodes the source files its spans point into from the untracked source map. An edit that
//! keeps every definition's line and column, such as a longer comment above an item or after
//! the last one, then keeps the old file's length, hash, and byte offsets in the new metadata,
//! which a dependent reads as the crate's spans. Each session records its local sources here
//! beside its incremental state. A session whose sources differ from the last's, and whose
//! metadata rustc would reuse, stops before writing it; the run then deletes the saved copy,
//! which makes rustc discard the last session, and compiles the crate again.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use rustc_middle::dep_graph::{WorkProduct, WorkProductId};
use rustc_middle::ty::TyCtxt;
use rustc_session::config::OutputType;
use rustc_span::FileName;
use rustc_span::def_id::LOCAL_CRATE;

/// The file in a session's incremental directory naming the sources it compiled.
const SOURCES: &str = "rust2-sources";

/// Set on the compile that replaces a stopped one, which must not stop again.
const RECOMPILED: &str = "RUST2_DRIVER_RECOMPILED";

/// The last session's saved metadata, if rustc would reuse it although the crate's sources
/// changed since. Records this session's sources either way.
pub(crate) fn stale(tcx: TyCtxt<'_>) -> Option<PathBuf> {
	let session = tcx.incr_comp_session?;
	let sources = sources(tcx);
	// A failed write leaves the next session without a record, which it treats as changed.
	let _ = std::fs::write(session.new_session_directory.join(SOURCES), &sources);
	let old = session.old_session_directory.as_deref()?;
	let id = WorkProductId::from_cgu_name(WorkProduct::METADATA_WORKPRODUCT_CGU_NAME);
	let saved = tcx.dep_graph.previous_work_product(&id)?;
	if std::fs::read_to_string(old.join(SOURCES)).is_ok_and(|last| last == sources) {
		return None;
	}
	tcx.dep_graph.try_mark_green(tcx, &tcx.metadata_dep_node())?;
	Some(old.join(&saved.saved_files[OutputType::Metadata.extension()]))
}

/// Each local source file's identity, length, and hash, one a line.
fn sources(tcx: TyCtxt<'_>) -> String {
	let mut lines: Vec<String> = tcx
		.sess
		.source_map()
		.files()
		.iter()
		.filter(|file| file.cnum == LOCAL_CRATE && matches!(file.name, FileName::Real(_)))
		.map(|file| {
			format!(
				"{:?} {} {}\n",
				file.stable_id, file.unnormalized_source_len, file.src_hash
			)
		})
		.collect();
	lines.sort_unstable();
	lines.concat()
}

/// Compile again, as this process was run, once `saved`, the last session's metadata, is
/// gone, so rustc starts the crate's incremental state afresh.
pub(crate) fn recompile(saved: &Path) -> ExitCode {
	if std::env::var_os(RECOMPILED).is_some() {
		eprintln!(
			"rust2: rustc would still reuse {} after its session was discarded",
			saved.display()
		);
		return ExitCode::FAILURE;
	}
	if let Err(err) = std::fs::remove_file(saved) {
		eprintln!("rust2: removing stale metadata {}: {err}", saved.display());
		return ExitCode::FAILURE;
	}
	let status = std::env::current_exe().and_then(|exe| {
		Command::new(exe)
			.args(std::env::args_os().skip(1))
			.env(RECOMPILED, "1")
			.status()
	});
	match status {
		Ok(status) => ExitCode::from(status.code().and_then(|code| u8::try_from(code).ok()).unwrap_or(1)),
		Err(err) => {
			eprintln!("rust2: compiling again: {err}");
			ExitCode::FAILURE
		}
	}
}
