// Swift 6.3.3, Xcode 26.6's, aborts in `SILGenCleanup` on a function that both evaluates `&&` and
// leaves a `catch` pattern unmatched after a `do` whose calls throw one typed error: "Found outside
// of lifetime use?!". Swift 6.4 compiles it (https://github.com/swiftlang/swift/issues/89787). A
// `do throws(any Error)` avoids it, as `moq/moq.swift` writes each. `-DTYPED` compiles the form
// that aborts: once every Xcode CI installs compiles it, those can go.

struct StringError: Error {
	let error: String
}

enum CallError<E: Error>: Error {
	case check(String)
	case err(E)
}

func parse(_ text: String) throws(CallError<StringError>) {
	throw .err(StringError(error: text))
}

func script(_ count: Int) throws {
	print(count > 1 && count < 3)
	#if TYPED
	do {
		try parse("x")
	} catch CallError<StringError>.err(let e) {
		print(e.error)
	}
	#else
	do throws(any Error) {
		try parse("x")
	} catch CallError<StringError>.err(let e) {
		print(e.error)
	}
	#endif
}
