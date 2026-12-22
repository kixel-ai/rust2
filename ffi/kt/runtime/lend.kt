/**
 * A checked `&str` of a copy of this text, which Rust holds until the borrow closes, for calls
 * to lend from or to share.
 */
fun Str.asRef(): BorrowedStr {
	val loan = LongArray(5)
	_Native.__str_as_ref(bytes, loan)
	val len = loan[1]
	val lender = loan[4]
	return BorrowedStr(_Native, loan[0], len, loan[2], loan[3], free = __Drop { _Native.__buf_free(it, len, lender) })
}

/**
 * A checked `&[u8]` of a copy of these bytes, which Rust holds until the borrow closes, for
 * calls to lend from or to share.
 */
fun Bytes.asRef(): BorrowedBytes {
	val loan = LongArray(5)
	_Native.__buf_as_ref(held, owner, start, size, loan)
	val len = loan[1]
	val lender = loan[4]
	return BorrowedBytes(_Native, loan[0], len, loan[2], loan[3], free = __Drop { _Native.__buf_free(it, len, lender) })
}

