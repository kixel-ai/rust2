// Swift 6.3.3 through 6.4.4 crash at `-O` splitting an async function that boxes a typed error
// itself. LLVM merges the last store into the boxed error with the null another throw stores in
// the `swifterror` slot, through a phi of their addresses, and `emitSetAndGetSwiftErrorValueAround`
// takes the phi for a call (https://github.com/llvm/llvm-project/issues/59284). So a generated async
// body throws through an untyped function, as `status` is here. `-DTYPED` compiles the form that
// crashes: once it compiles, `ffi/swift`'s `statusAsync` and `onAsync` can go.

struct CheckError: Error {
	let function: String
	let message: String
}

final class RustError: Error {}

public enum Format {
	case hang
	case msf

	var raw: UInt32 {
		switch self {
		case .hang: return 0
		case .msf: return 1
		}
	}
}

@_silgen_name("status_message") func message(_ status: Int32) -> UnsafePointer<CChar>
@_silgen_name("start_future") func start(
	_ source: OpaquePointer?, _ format: UInt32, _ secs: UInt64, _ nanos: UInt32,
	_ err: UnsafeMutablePointer<OpaquePointer?>, _ future: UnsafeMutablePointer<OpaquePointer?>,
	_ status: UnsafeMutablePointer<Int32>
) -> UInt32

func failure(_ status: Int32, _ what: StaticString) -> CheckError {
	CheckError(function: "\(what)", message: String(cString: message(status)))
}

#if TYPED
func status(_ status: Int32, _ what: StaticString) throws(CheckError) {
	if status != 0 {
		throw failure(status, what)
	}
}
#else
func status(_ status: Int32, _ what: StaticString) throws {
	if status != 0 {
		throw failure(status, what)
	}
}
#endif

func first<T: ~Copyable>(_ call: () throws -> T?) rethrows -> T? {
	try call()
}

nonisolated(nonsending) func run<T: ~Copyable>(
	_ future: OpaquePointer?, _ poll: (OpaquePointer?) throws -> T?
) async throws -> T {
	var output: T? = nil
	try await withTaskCancellationHandler {
		while true {
			try Task.checkCancellation()
			if let ready = try poll(future) {
				output = consume ready
				return
			}
			await withUnsafeContinuation { (_: UnsafeContinuation<Void, Never>) in }
		}
	} onCancel: {
	}
	return output.take()!
}

public struct Release: ~Copyable {
	nonisolated(nonsending) public static func open(
		_ source: OpaquePointer?, _ format: Format, _ secs: UInt64, _ nanos: UInt32
	) async throws -> Release {
		var future: OpaquePointer? = nil
		if let ready: Release = try first({
			var code: Int32 = 0
			var err: OpaquePointer? = nil
			let poll = start(source, format.raw, secs, nanos, &err, &future, &code)
			try status(code, "Release.open")
			switch poll {
			case 2: throw RustError()
			default: return nil
			}
		}) {
			return ready
		}
		return try await run(future) { _ in nil }
	}
}
