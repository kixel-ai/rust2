//! Stable Rust also exercises the report used by both browser builds.
#[path = "../harness/report.rs"]
mod report;

#[test]
fn streaming() {
	assert!(!report::run().is_empty());
}
