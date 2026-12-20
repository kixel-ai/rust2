use super::*;

/// A teardown racing with the host's call must never release its submitter early.
#[test]
fn abandon_only_pending_jobs() {
	for abandon_first in [true, false] {
		let slot = OnceLock::<Arc<Job>>::new();
		let mut ran = false;
		let mut run = ManuallyDrop::new(|| {
			let job = slot.get().unwrap();
			job.abandon();
			ran = job.outcome().is_none();
		});
		// SAFETY: the scoped host alone runs the job. The submitter keeps its
		// closure alive until the host has returned, even on a failed assertion.
		let (job, submitted) = unsafe { Job::submit(Run::new(&mut run)) };
		assert!(slot.set(job.clone()).is_ok());
		let outcome = std::thread::scope(|scope| {
			scope.spawn(move || {
				if abandon_first {
					job.abandon();
				}
				job.run();
				job.abandon();
			});
			submitted.wait()
		});
		assert_eq!(ran, !abandon_first);
		assert_eq!(matches!(outcome, Outcome::Abandoned), abandon_first);
	}
}
