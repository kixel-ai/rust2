//! A single synchronous request while rustc can still emit the child's diagnostics.
use crate::span::Spans;
use rust2_ir::extract::{CallbackContext, CallbackReply, CallbackRequest, config::env};
use rust2_ir::span::{Session, session};
use rust2_ir::{Child, Target, report::Report};
use std::process::{Command, Stdio};

pub(crate) fn call(
	ctx: &CallbackContext,
	request: CallbackRequest<&Target, &Report>,
	spans: &Spans<'_>,
) -> Result<CallbackReply, String> {
	let mut child = Command::new(&ctx.ffi_exe)
		.env(env::CALLBACK, "1")
		.env_remove("RUSTC")
		.env_remove("RUSTC_WRAPPER")
		.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.map_err(|e| format!("starting callback {}: {e}", ctx.ffi_exe.display()))?;
	let stdin = child.stdin.take().expect("piped stdin");
	// Drain both output streams even if the generator exits before reading its input.
	let (output, sent) = std::thread::scope(|scope| {
		let writer = scope.spawn(move || {
			session(Session::Compiler, || {
				let mut input = std::io::BufWriter::new(stdin);
				serde_json::to_writer(&mut input, &request).map_err(|e| e.to_string())?;
				std::io::Write::flush(&mut input).map_err(|e| e.to_string())
			})
		});
		(child.wait_with_output(), writer.join())
	});
	let output = output.map_err(|e| format!("waiting for callback: {e}"))?;
	let failure = |why: &str| {
		format!(
			"callback {why} ({}): {}",
			output.status,
			String::from_utf8_lossy(&output.stderr).trim()
		)
	};
	if !output.status.success() {
		return Err(failure("failed"));
	}
	sent.map_err(|_| failure("writer panicked"))?
		.map_err(|e| failure(&format!("sending request: {e}")))?;
	let reply = session(Session::Compiler, || serde_json::from_slice(&output.stdout))
		.map_err(|e| failure(&format!("invalid reply: {e}")))?;
	if let CallbackReply::Export { diagnostics, .. } = &reply {
		for diagnostic in diagnostics {
			let notes = diagnostic.children.iter().filter_map(|child| match child {
				Child::Note(span, _) => *span,
				_ => None,
			});
			for span in diagnostic.span.into_iter().chain(notes) {
				if !span.is_dummy() && spans.span(span).is_dummy() {
					return Err(failure(&format!("unknown session span {}", span.session_id())));
				}
			}
		}
	}
	Ok(reply)
}
