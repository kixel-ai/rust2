//! Each wrapper owns its action on the current-thread runtime. Concurrent compiler requests
//! have task-local outcomes so their hits and misses never change the enclosing script's record.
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

#[cfg(target_os = "linux")]
tokio::task_local! {static COMPILER: Cell<Attempt>;}

#[cfg(target_os = "linux")]
/// Publish one compiler outcome on behalf of the waiting trampoline.
pub async fn broker<T>(job: impl Future<Output = Result<(u8, T), String>>) -> Result<(u8, T), String> {
	COMPILER
		.scope(
			Cell::new(Attempt {
				outcome: Outcome::Bypassed,
				incomplete: false,
			}),
			async {
				let result = job.await;
				// On a handler error the trampoline owns the fallback or the failure.
				if Summary::enabled()
					&& let Ok((code, _)) = &result
				{
					publish(
						COMPILER.with(Cell::get),
						if *code == 0 {
							ExitCode::SUCCESS
						} else {
							ExitCode::FAILURE
						},
					);
				}
				result
			},
		)
		.await
}

fn update(change: impl FnOnce(&mut Attempt)) {
	#[cfg(target_os = "linux")]
	if let Ok(mut attempt) = COMPILER.try_with(Cell::get) {
		change(&mut attempt);
		COMPILER.with(|cell| cell.set(attempt));
		return;
	}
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
	publish(attempt, code);
}

fn publish(attempt: Attempt, code: ExitCode) {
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
