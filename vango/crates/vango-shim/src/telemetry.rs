//! Each wrapper process serves one action on its current-thread runtime. Only that thread
//! decides the outcome, including after a fork and before returning control to Cargo.
use std::{cell::Cell, process::ExitCode};
use vango_cache::{
	Error, Source,
	telemetry::{Miss, Outcome, Summary},
};

#[derive(Clone, Copy)]
struct Attempt {
	outcome: Outcome,
	incomplete: bool,
}

thread_local! {
	static ATTEMPT: Cell<Option<Attempt>> = const { Cell::new(None) };
}

pub fn run(action: impl FnOnce() -> ExitCode) -> ExitCode {
	if !Summary::enabled() {
		return action();
	}
	ATTEMPT.set(Some(Attempt {
		outcome: Outcome::Bypassed,
		incomplete: false,
	}));
	let code = action();
	finish(code);
	code
}

fn update(change: impl FnOnce(&mut Attempt)) {
	if let Some(mut attempt) = ATTEMPT.get() {
		change(&mut attempt);
		ATTEMPT.set(Some(attempt));
	}
}

/// A compiler query produces no build action.
pub fn probe() {
	ATTEMPT.set(None);
}

pub fn incomplete() {
	update(|attempt| attempt.incomplete = true);
}

/// Keep the most specific explanation across observations, namespaces and a producer wait.
pub fn miss(reason: Miss) {
	update(|attempt| {
		attempt.outcome = Outcome::Compiled(Some(match attempt.outcome {
			Outcome::Compiled(Some(previous)) => previous.max(reason),
			_ => reason,
		}));
	});
}

/// A failed lookup can leave the reason unknown even though we observe execution.
pub fn executing() {
	update(|attempt| {
		if matches!(attempt.outcome, Outcome::Bypassed) {
			attempt.outcome = Outcome::Compiled(None);
		}
	});
}

pub fn error(error: &Error) {
	match error {
		Error::Busy => miss(Miss::Busy),
		Error::Corrupt(_) => miss(Miss::Corrupt),
		// A transport failure tells us nothing about whether an observation matched.
		_ => incomplete(),
	}
}

pub fn hit(source: Option<Source>) {
	update(|attempt| attempt.outcome = Outcome::Hit(source));
}

pub fn bypass() {
	update(|attempt| attempt.outcome = Outcome::Bypassed);
}

/// The uploader can outlive Cargo. Taking the attempt here prevents a second record at exit.
pub fn finish(code: ExitCode) {
	let Some(attempt) = ATTEMPT.take() else { return };
	let mut summary = Summary::default();
	summary.incomplete = attempt.incomplete || matches!(attempt.outcome, Outcome::Bypassed);
	summary.record(if code == ExitCode::SUCCESS {
		attempt.outcome
	} else {
		Outcome::Failed
	});
	summary.publish();
}

#[cfg(test)]
mod test;
