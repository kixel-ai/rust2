use super::*;

#[test]
fn ancillary_warnings_preserve_the_lookup_miss() {
	ATTEMPT.set(Some(Attempt {
		outcome: Outcome::Bypassed,
		incomplete: false,
	}));
	miss(Miss::InputMismatch);
	crate::compile::warn(&Error::Busy);
	crate::compile::warn(&Error::Invalid("seed"));
	let attempt = ATTEMPT.take().unwrap();
	assert!(matches!(attempt.outcome, Outcome::Compiled(Some(Miss::InputMismatch))));
	assert!(!attempt.incomplete);
}
