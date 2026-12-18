use super::*;

#[test]
fn readers_and_writers_are_send() {
	// A web module runs Rust on JavaScript's one thread, and a handle crosses it as a token.
	fn sent<T: Send>() {}
	sent::<Reader>();
	sent::<ByteReader>();
	sent::<Writer>();
	fn shared<T: Send + Sync>() {}
	shared::<Error>();
}

#[test]
fn an_error_info_is_three_words() {
	// host.ts writes the message's token, whether a code follows, and the code, a word each.
	assert_eq!(size_of::<host::Info>(), 3 * size_of::<u32>());
	assert_eq!(std::mem::offset_of!(host::Info, has_code), 4);
	assert_eq!(std::mem::offset_of!(host::Info, code), 8);
}
