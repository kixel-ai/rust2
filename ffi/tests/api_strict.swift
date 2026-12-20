// Each case must fail Swift compilation.
import Api

#if MOVED
func moved() {
	let c = try! Counter.new("c", 0)
	_ = try! c.intoLabel(nil)
	_ = try! c.get()
}
#endif

#if BOXED_MOVED
func boxedMoved() {
	let tail = try! Node.new(1, nil)
	_ = try! Node.new(2, tail)
	_ = try! tail.sum()
}
#endif

#if LENT_MOVED
func lentMoved() {
	var registry = try! Registry.new(Counter.new("c", 0))
	_ = try! registry.edit { counter in
		_ = try! counter.intoLabel(nil)
		return false
	}
}
#endif

#if SPAN_KEPT
/// Keeps a span Rust lent past the call it was lent for.
func spanKept() {
	Bytes("ab".utf8).withSpan { whole in
		nonisolated(unsafe) var kept: Swift.Span<UInt8>? = nil
		_ = try! visitChunks(whole, 1) { chunk in
			kept = chunk
			return 0
		}
		print(kept?.count ?? 0)
	}
}
#endif

#if LENT_KEPT
/// Holds a lent tally past the call it was lent for.
final class Kept: @unchecked Sendable {
	var tally: Tally?
}

func lentKept() {
	let kept = Kept()
	_ = try! peek(Tally.new()) { lent in
		kept.tally = lent
		return 0
	}
}
#endif

#if SHARED_MUTATION
func sharedMutation(_ shelf: borrowing Shelf) throws {
	var book = try shelf.book(0)
	try book.retitle("changed")
}
#endif

#if WRONG_ERROR
func wrongError() throws(CheckError) {
	_ = try divide(1, 0)
}
#endif
