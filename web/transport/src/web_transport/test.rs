use super::session::cut;

#[test]
fn a_close_reason_keeps_whole_characters_within_1024_bytes() {
	assert_eq!(cut("bye"), "bye");
	assert_eq!(cut(""), "");
	let long = "a".repeat(2000);
	assert_eq!(cut(&long).len(), 1024);
	let exact = "a".repeat(1024);
	assert_eq!(cut(&exact), exact);
	// "é" is two bytes, so one starting at byte 1023 ends past 1024 and is dropped whole.
	let straddle = format!("{}é", "a".repeat(1023));
	assert_eq!(cut(&straddle), "a".repeat(1023));
	// Four-byte characters from byte 0: 256 of them fill 1024 bytes exactly.
	let wide = "🦀".repeat(300);
	assert_eq!(cut(&wide), "🦀".repeat(256));
	let offset = format!("ab{}", "🦀".repeat(300));
	assert_eq!(cut(&offset), format!("ab{}", "🦀".repeat(255)));
}

#[test]
fn the_highest_priority_stays_highest() {
	// 2^63 less 1024 is the f64 next below 2^63, which `long long` wraps to its lowest.
	assert_eq!(super::stream::MAX_ORDER, f64::from_bits((2f64.powi(63)).to_bits() - 1));
	assert!(super::stream::MAX_ORDER < i64::MAX as f64);
	assert_eq!(super::stream::MAX_ORDER as i64, i64::MAX - 1023);
}
