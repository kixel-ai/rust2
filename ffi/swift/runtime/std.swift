// rust2-std's Swift: the types every rust2 export's Swift shares, whatever its prefix, over the
// C types of `std.h`, so two exports in one app agree on them. It names no export's C function:
// a buffer Rust returned frees and shares through its owner's vtable. `_BufOwner` and each member
// whose name starts with `unsafe` are for generated bindings alone: marked `@unsafe`, a caller
// building with `-strict-memory-safety` is told it breaks what Rust relies on.

#if canImport(FoundationEssentials)
import FoundationEssentials
#else
import Foundation
#endif
import CRust2Std

/// An IPv4 address, as Rust's `Ipv4Addr` holds it.
public struct Ipv4Addr: Hashable, Sendable {
	/// Its 32 bits, the first octet highest, as Rust's `to_bits` gives them.
	public var bits: UInt32

	@inlinable public init(bits: UInt32) {
		self.bits = bits
	}

	/// The address `a.b.c.d`.
	@inlinable public init(_ a: UInt8, _ b: UInt8, _ c: UInt8, _ d: UInt8) {
		bits = UInt32(a) << 24 | UInt32(b) << 16 | UInt32(c) << 8 | UInt32(d)
	}

	/// The address of `octets`, in network order, or nil unless it holds exactly 4.
	@inlinable public init?(octets: some Swift.Collection<UInt8>) {
		guard octets.count == 4 else { return nil }
		bits = octets.reduce(0) { $0 << 8 | UInt32($1) }
	}

	/// Its 4 octets, in network order.
	@inlinable public var octets: [UInt8] {
		[24, 16, 8, 0].map { UInt8(truncatingIfNeeded: bits >> $0) }
	}
}

/// An IPv6 address, as Rust's `Ipv6Addr` holds it.
public struct Ipv6Addr: Hashable, Sendable {
	/// Its 128 bits, the first octet highest, as Rust's `to_bits` gives them.
	public var bits: U128

	@inlinable public init(bits: U128) {
		self.bits = bits
	}

	/// The address of `octets`, in network order, or nil unless it holds exactly 16.
	@inlinable public init?(octets: some Swift.Collection<UInt8>) {
		guard octets.count == 16 else { return nil }
		let high = octets.prefix(8).reduce(0) { $0 << 8 | UInt64($1) }
		bits = U128(high: high, low: octets.dropFirst(8).reduce(0) { $0 << 8 | UInt64($1) })
	}

	/// Its 16 octets, in network order.
	@inlinable public var octets: [UInt8] {
		[bits.high, bits.low].flatMap { half in stride(from: 56, through: 0, by: -8).map { UInt8(truncatingIfNeeded: half >> $0) } }
	}
}

/// An IP address of either family, as Rust's `IpAddr`.
public enum IpAddr: Hashable, Sendable {
	case v4(Ipv4Addr)
	case v6(Ipv6Addr)
}

/// An IPv4 socket address, as Rust's `SocketAddrV4`.
public struct SocketAddrV4: Hashable, Sendable {
	public var ip: Ipv4Addr
	public var port: UInt16

	@inlinable public init(ip: Ipv4Addr, port: UInt16) {
		self.ip = ip
		self.port = port
	}
}

/// An IPv6 socket address, as Rust's `SocketAddrV6`.
public struct SocketAddrV6: Hashable, Sendable {
	public var ip: Ipv6Addr
	public var port: UInt16
	/// Its flow label.
	public var flowinfo: UInt32
	/// Its scope, as an interface index.
	public var scopeId: UInt32

	@inlinable public init(ip: Ipv6Addr, port: UInt16, flowinfo: UInt32 = 0, scopeId: UInt32 = 0) {
		self.ip = ip
		self.port = port
		self.flowinfo = flowinfo
		self.scopeId = scopeId
	}
}

/// A socket address of either family, as Rust's `SocketAddr`.
public enum SocketAddr: Hashable, Sendable {
	case v4(SocketAddrV4)
	case v6(SocketAddrV6)

	/// `ip` at `port`, with no flow label or scope for IPv6, as Rust's `SocketAddr::new`.
	@inlinable public init(ip: IpAddr, port: UInt16) {
		switch ip {
		case .v4(let ip): self = .v4(SocketAddrV4(ip: ip, port: port))
		case .v6(let ip): self = .v6(SocketAddrV6(ip: ip, port: port))
		}
	}

	/// Its IP, of its family.
	@inlinable public var ip: IpAddr {
		switch self {
		case .v4(let addr): return .v4(addr.ip)
		case .v6(let addr): return .v6(addr.ip)
		}
	}

	/// Its port.
	@inlinable public var port: UInt16 {
		switch self {
		case .v4(let addr): return addr.port
		case .v6(let addr): return addr.port
		}
	}
}

/// A Rust `Duration`: whole seconds and the nanoseconds past them, below a second, so it
/// holds every value Rust's does and no other.
public struct RustDuration: Hashable, Comparable, Sendable {
	public let secs: UInt64
	/// Below 1,000,000,000.
	public let nanos: UInt32

	/// The duration C holds, whose `nanos` a binding checked is below a second. For bindings alone.
	@unsafe @inlinable public init(unsafeC c: std_duration) {
		secs = c.secs
		nanos = c.nanos
	}

	/// `secs` seconds and `nanos` nanoseconds, throwing unless `nanos` is below a second.
	@inlinable public init(secs: UInt64, nanos: UInt32) throws(CheckError) {
		guard nanos < 1_000_000_000 else {
			throw CheckError(function: "RustDuration(secs:nanos:)", message: "\(nanos) nanoseconds are a second or more")
		}
		self.init(unsafeC: std_duration(secs: secs, nanos: nanos))
	}

	/// `secs` whole seconds.
	@inlinable public static func seconds(_ secs: UInt64) -> RustDuration {
		RustDuration(unsafeC: std_duration(secs: secs, nanos: 0))
	}

	/// `millis` milliseconds, as Rust's `from_millis`.
	@inlinable public static func milliseconds(_ millis: UInt64) -> RustDuration {
		RustDuration(unsafeC: std_duration(secs: millis / 1000, nanos: UInt32(millis % 1000) * 1_000_000))
	}

	/// `micros` microseconds, as Rust's `from_micros`.
	@inlinable public static func microseconds(_ micros: UInt64) -> RustDuration {
		RustDuration(unsafeC: std_duration(secs: micros / 1_000_000, nanos: UInt32(micros % 1_000_000) * 1000))
	}

	/// `nanos` nanoseconds, as Rust's `from_nanos`.
	@inlinable public static func nanoseconds(_ nanos: UInt64) -> RustDuration {
		RustDuration(unsafeC: std_duration(secs: nanos / 1_000_000_000, nanos: UInt32(nanos % 1_000_000_000)))
	}

	/// `duration`, throwing for one that is negative, has a part below a nanosecond, or is
	/// past Rust's longest, `UInt64.max` seconds and 999,999,999 nanoseconds.
	@inlinable public init(_ duration: Swift.Duration) throws(CheckError) {
		let what = "RustDuration(_:)"
		guard duration >= .zero else {
			throw CheckError(function: what, message: "a negative duration")
		}
		guard duration <= RustDuration.longest else {
			throw CheckError(function: what, message: "a duration past Rust's longest")
		}
		// In halves, since `components` gives Int64's seconds, and Rust's are UInt64's.
		let half = duration / 2
		let (secs, attos) = half.components
		let odd = (duration - half * 2).components.attoseconds
		let (whole, part) = (attos * 2 + odd).quotientAndRemainder(dividingBy: 1_000_000_000)
		guard part == 0 else {
			throw CheckError(function: what, message: "a duration with a part below a nanosecond")
		}
		// `whole` is below two seconds' nanoseconds.
		let carry = whole >= 1_000_000_000
		self.init(unsafeC: std_duration(secs: UInt64(secs) * 2 + (carry ? 1 : 0), nanos: UInt32(carry ? whole - 1_000_000_000 : whole)))
	}

	/// Rust's longest `Duration`, which `Swift.Duration` holds.
	@inlinable static var longest: Swift.Duration {
		.seconds(Int64.max) * 2 + .seconds(1) + .nanoseconds(999_999_999)
	}

	/// It as a `Swift.Duration`, which holds every Rust `Duration`.
	@inlinable public var duration: Swift.Duration {
		// Past Int64's seconds, as Rust's may be, in halves.
		Swift.Duration.seconds(Int64(secs >> 1)) * 2 + .seconds(Int64(secs & 1)) + .nanoseconds(Int64(nanos))
	}

	@inlinable public static func < (a: RustDuration, b: RustDuration) -> Bool {
		(a.secs, a.nanos) < (b.secs, b.nanos)
	}
}

/// An OS path, as Rust's `PathBuf` holds it: its bytes, which on Unix need not be UTF-8,
/// shared with Rust's buffer as `Bytes` are.
public struct PathBuf: Hashable, Sendable, Swift.ExpressibleByStringLiteral {
	/// Its bytes as the OS holds them on Unix, or WTF-8 on Windows: UTF-8 for any path
	/// that has a UTF-8 form.
	public let bytes: Bytes

	/// The path of the OS's `bytes`, which on Unix may be any.
	@inlinable public init(bytes: Bytes) {
		self.bytes = bytes
	}

	/// The path `string` names.
	@inlinable public init(_ string: Swift.String) {
		self.init(bytes: Bytes(Data(string.utf8)))
	}

	@inlinable public init(stringLiteral string: Swift.String) {
		self.init(string)
	}

	/// Its text, or nil if its bytes are not UTF-8.
	@inlinable public var string: Swift.String? {
		var iterator = bytes.makeIterator()
		var parser = Unicode.UTF8.ForwardParser()
		while true {
			switch parser.parseScalar(from: &iterator) {
			case .valid: continue
			case .emptyInput: return Swift.String(decoding: bytes, as: UTF8.self)
			case .error: return nil
			}
		}
	}
}

/// Bytes as Rust holds them: Rust's stay in the buffer it returned, shared without a copy
/// by every `Bytes` and slice reading them and passed back to Rust uncopied, and Swift's are
/// a `Data`. Rust's are never lent as a `Data`, so nothing writes into the buffer Rust shares.
public struct Bytes: Hashable, Sendable, RandomAccessCollection {
	/// The bytes: Swift's, or a view of Rust's buffer that keeps `owner` alive.
	@usableFromInline let storage: Data
	/// Rust's buffer holding the bytes, or nil for Swift's.
	@usableFromInline let owner: _BufOwner?

	/// Bytes in `storage`, a view of `owner`'s buffer if it is set.
	@inlinable init(storage: Data, owner: _BufOwner?) {
		self.storage = storage
		self.owner = owner
	}

	/// The bytes of `owner`'s buffer, read in place and freed with the last `Bytes` reading
	/// them. For bindings alone.
	@inlinable public init(owner: _BufOwner) {
		guard let ptr = owner.buf.ptr, owner.buf.len > 0 else {
			self.init()
			return
		}
		let storage = Data(
			bytesNoCopy: UnsafeMutableRawPointer(mutating: ptr), count: owner.buf.len,
			deallocator: .custom { _, _ in Swift.withExtendedLifetime(owner) {} })
		// `Data` copies a few bytes inline, freeing Rust's buffer at once: those are Swift's.
		self.init(storage: storage, owner: owner.holds(storage) ? owner : nil)
	}

	/// The bytes, which a binding reads in place: written, Rust's would change under every
	/// `Bytes` sharing them. For bindings alone.
	@unsafe @inlinable public var unsafeStorage: Data { storage }

	/// Rust's buffer holding the bytes, or nil for Swift's, which a binding shares with Rust.
	/// For bindings alone.
	@unsafe @inlinable public var unsafeOwner: _BufOwner? { owner }

	/// No bytes.
	@inlinable public init() {
		self.init(storage: Data(), owner: nil)
	}

	/// `data`'s bytes, sharing its storage as `Data` does: a call passing them lends them to
	/// Rust, which copies them where it keeps them.
	@inlinable public init(_ data: Data) {
		self.init(storage: data, owner: nil)
	}

	/// `bytes`, copied.
	@inlinable public init(_ bytes: some Swift.Sequence<Swift.UInt8>) {
		self.init(Data(bytes))
	}

	/// `span`'s bytes, copied, as a closure keeps bytes Rust lent it.
	@inlinable public init(_ span: borrowing Swift.Span<Swift.UInt8>) {
		self.init(span.withUnsafeBufferPointer { Data(buffer: $0) })
	}

	/// The bytes as a `Data`: Swift's as they are, and Rust's copied.
	@inlinable public var data: Data {
		owner == nil ? storage : Data(storage)
	}

	/// Indices count from the bytes sliced from, as `Data`'s do.
	@inlinable public var startIndex: Swift.Int { storage.startIndex }
	@inlinable public var endIndex: Swift.Int { storage.endIndex }

	@inlinable public subscript(i: Swift.Int) -> Swift.UInt8 {
		storage[i]
	}

	/// The bytes in `bounds`, sharing these without a copy.
	@inlinable public subscript(bounds: Swift.Range<Swift.Int>) -> Bytes {
		let slice = storage[bounds]
		// `Data` may copy a short slice inline: those bytes are Swift's.
		return Bytes(storage: slice, owner: owner.flatMap { $0.holds(slice) ? $0 : nil })
	}

	/// Run `body` with the bytes in place, as a span the compiler keeps it from keeping.
	@inlinable public func withSpan<R: ~Copyable>(_ body: (Swift.Span<Swift.UInt8>) throws -> R) rethrows -> R {
		var result: R? = nil
		try storage.withUnsafeBytes { raw in
			result = try body(Swift.Span(_unsafeBytes: raw))
		}
		return result.take()!
	}

	/// Whether `a` and `b` hold the same bytes, wherever each keeps them.
	@inlinable public static func == (a: Bytes, b: Bytes) -> Swift.Bool {
		a.storage == b.storage
	}

	@inlinable public func hash(into hasher: inout Swift.Hasher) {
		storage.hash(into: &hasher)
	}
}

/// A Rust `u128`, as its two halves, until the deployment target allows Swift's `UInt128`.
public struct U128: Hashable, Comparable, Sendable, CustomStringConvertible, Swift.ExpressibleByIntegerLiteral {
	public var high: UInt64
	public var low: UInt64

	@inlinable public init(high: UInt64, low: UInt64) {
		self.high = high
		self.low = low
	}

	@inlinable public init(_ value: UInt64) {
		self.init(high: 0, low: value)
	}

	@inlinable public init(integerLiteral value: UInt64) {
		self.init(value)
	}

	@inlinable public static func < (a: U128, b: U128) -> Bool {
		(a.high, a.low) < (b.high, b.low)
	}

	/// Its decimal digits.
	@inlinable public var description: Swift.String {
		if high == 0 {
			return Swift.String(low)
		}
		// Split off the last 19 digits, as 10^19 is the largest power of ten a UInt64 holds.
		let base: UInt64 = 10_000_000_000_000_000_000
		let (q, r) = high.quotientAndRemainder(dividingBy: base)
		let (lowQ, digits) = base.dividingFullWidth((r, low))
		let tail = Swift.String(digits)
		return U128(high: q, low: lowQ).description + Swift.String(repeating: "0", count: 19 - tail.count) + tail
	}
}

/// A Rust `i128`, as the two halves of its two's complement bits, until the deployment
/// target allows Swift's `Int128`.
public struct I128: Hashable, Comparable, Sendable, CustomStringConvertible, Swift.ExpressibleByIntegerLiteral {
	/// Its high 64 bits, which hold its sign.
	public var high: Int64
	public var low: UInt64

	@inlinable public init(high: Int64, low: UInt64) {
		self.high = high
		self.low = low
	}

	@inlinable public init(_ value: Int64) {
		self.init(high: value < 0 ? -1 : 0, low: UInt64(bitPattern: value))
	}

	@inlinable public init(integerLiteral value: Int64) {
		self.init(value)
	}

	@inlinable public static func < (a: I128, b: I128) -> Bool {
		(a.high, a.low) < (b.high, b.low)
	}

	/// Its decimal digits, after a `-` if negative.
	@inlinable public var description: Swift.String {
		guard high < 0 else {
			return U128(high: UInt64(high), low: low).description
		}
		// Its magnitude, which a `U128` holds even for the least `i128`.
		let low = ~self.low &+ 1
		let high = ~UInt64(bitPattern: self.high) &+ (low == 0 ? 1 : 0)
		return "-" + U128(high: high, low: low).description
	}
}

/// Rust's `NonZero<T>`: an integer that is never zero, of any width, `U128` and `I128` too.
public struct NonZero<T: Hashable & Comparable & Sendable & CustomStringConvertible & Swift.ExpressibleByIntegerLiteral>: Hashable, Comparable, Sendable, CustomStringConvertible {
	/// The integer, never zero, as Rust's `get`.
	public let value: T

	/// `value`, which a binding checked is not zero. For bindings alone.
	@unsafe @inlinable public init(unsafeUnchecked value: T) {
		self.value = value
	}

	/// `value`, throwing for a zero.
	@inlinable public init(_ value: T) throws(CheckError) {
		guard value != 0 else {
			throw CheckError(function: "NonZero(_:)", message: "a NonZero is zero")
		}
		self.value = value
	}

	@inlinable public static func < (a: NonZero, b: NonZero) -> Swift.Bool { a.value < b.value }

	@inlinable public var description: Swift.String { value.description }
}

/// Rust's `Option<T>` inside another `Option`, which is a Swift optional of it: only the inner
/// level is this, since a Swift optional of an optional flattens where a literal or a cast
/// meets it, losing which level was `None`.
public enum Option<Wrapped: ~Copyable>: ~Copyable {
	case none
	case some(Wrapped)
}

extension Option: Copyable where Wrapped: Copyable {}

extension Option: Sendable where Wrapped: Sendable & ~Copyable {}

extension Option: Equatable where Wrapped: Equatable {}

extension Option: Hashable where Wrapped: Hashable {}

extension Option where Wrapped: ~Copyable {
	/// The value `optional` holds, if any.
	@inlinable public init(_ optional: consuming Wrapped?) {
		switch consume optional {
		case .some(let value): self = .some(value)
		case .none: self = .none
		}
	}
}

extension Option {
	/// It as a Swift optional.
	@inlinable public var optional: Wrapped? {
		switch self {
		case .some(let value): return value
		case .none: return nil
		}
	}
}

/// Rust's `Result<T, E>` as a value inside another type: `ok` of its value, or `err` of its
/// error, which need not be a `Swift.Error`. A function's own `Result` returns its value or
/// throws its error instead. Not `Result`, which would shadow Swift's wherever this module is
/// imported, as `RustDuration` is not `Duration`.
public enum RustResult<Success: ~Copyable, Failure: ~Copyable>: ~Copyable {
	case ok(Success)
	case err(Failure)
}

extension RustResult: Copyable where Success: Copyable, Failure: Copyable {}

extension RustResult: Sendable where Success: Sendable & ~Copyable, Failure: Sendable & ~Copyable {}

extension RustResult: Equatable where Success: Equatable, Failure: Equatable {}

extension RustResult: Hashable where Success: Hashable, Failure: Hashable {}

/// The `()` a Rust function returned as its error, which holds nothing: what a call whose
/// `Result`'s error is `()` throws.
public struct UnitError: Swift.Error, Hashable, Sendable, CustomStringConvertible {
	@inlinable public init() {}

	@inlinable public var description: Swift.String { "()" }
}

/// A call Rust's rules refuse, thrown before any Rust runs: a handle borrowed in a way
/// the borrow checker forbids beside another call's, used once its value moved out or its
/// lend ended, an item called on a library whose target lacks it, or a value Rust's type
/// cannot hold given a runtime type's initializer, such as a zero given `NonZero`'s.
public struct CheckError: Swift.Error, CustomStringConvertible, Sendable {
	/// The function called, by its Swift name, or the runtime initializer.
	public let function: Swift.String
	/// What broke.
	public let message: Swift.String

	@inlinable public init(function: Swift.String, message: Swift.String) {
		self.function = function
		self.message = message
	}

	@inlinable public var description: Swift.String { "\(function): \(message)" }
}

/// A synchronous call that can fail before Rust runs or return a Rust error.
public enum CallError<E: Swift.Error>: Swift.Error, CustomStringConvertible {
	/// The binding refused the call.
	case check(CheckError)
	/// Rust returned `Err`.
	case err(E)

	/// Callbacks pass the underlying message back to Rust.
	@inlinable public var description: Swift.String {
		switch self {
		case .check(let check): check.description
		case .err(let error): "\(error)"
		}
	}
}

/// Where a seek counts its offset from, as swift-system's `FileDescriptor.SeekOrigin` and
/// Rust's `SeekFrom` do.
public enum SeekOrigin: Sendable {
	case start
	case current
	case end
}

/// Bytes Rust reads and seeks during the call it is lent to, as Rust's `Read + Seek`.
/// Rust calls it from any thread, one call at a time, and keeps it no longer than the call.
/// A method that throws fails Rust's read or seek with the error's description as its
/// `io::Error`'s message.
public protocol SeekableReader {
	/// Read at most `buffer.count` bytes into `buffer`, returning how many; 0 is the end.
	mutating func read(into buffer: UnsafeMutableRawBufferPointer) throws -> Swift.Int

	/// Move to `offset` bytes from `origin`, returning the new position from the start.
	mutating func seek(offset: Swift.Int64, from origin: SeekOrigin) throws -> Swift.UInt64

	/// Move to `offset` bytes from the start, as Rust's `SeekFrom::Start` takes a `UInt64`,
	/// returning the new position. Rust calls it only for an offset past `Int64.max`, which
	/// by default fails.
	mutating func seek(start offset: Swift.UInt64) throws -> Swift.UInt64
}

extension SeekableReader {
	@inlinable public mutating func seek(start offset: Swift.UInt64) throws -> Swift.UInt64 {
		guard let offset = Swift.Int64(exactly: offset) else { throw SeekPast() }
		return try seek(offset: offset, from: .start)
	}
}

/// A seek past `Int64.max` of a reader with no `seek(start:)` of its own.
@usableFromInline struct SeekPast: Swift.Error, CustomStringConvertible {
	@inlinable init() {}

	@inlinable var description: Swift.String { "a seek past Int64.max of a reader with no seek(start:)" }
}

/// The buffer Rust returned that `Bytes` read, freed through its owner's vtable once no `Bytes`
/// does, whichever library made it. For bindings alone.
public final class _BufOwner: @unchecked Swift.Sendable {
	@usableFromInline let buf: std_buf

	/// The owner of `buf`, a buffer Rust returned that nothing else owns.
	@unsafe @inlinable public init(unsafeBuf buf: std_buf) {
		self.buf = buf
	}

	/// Whether `data`'s bytes lie in this buffer rather than in a copy.
	@inlinable func holds(_ data: Data) -> Swift.Bool {
		guard let ptr = buf.ptr else { return false }
		return data.withUnsafeBytes { raw in
			guard let base = raw.baseAddress else { return false }
			let start = UnsafeRawPointer(ptr)
			return base >= start && base + raw.count <= start + buf.len
		}
	}

	deinit {
		guard let owner = buf.owner else { return }
		_BufOwner.vtable(owner).free(owner)
	}

	/// A second owner of `buf`, narrowed to `raw`, which must lie in it, for Rust to take.
	@unsafe @inlinable public func unsafeShare(_ raw: UnsafeRawBufferPointer) -> std_buf {
		guard let owner = buf.owner else {
			fatalError("a buffer has no owner to share")
		}
		return std_buf(
			ptr: raw.baseAddress!.assumingMemoryBound(to: UInt8.self), len: raw.count,
			owner: _BufOwner.vtable(owner).share(owner))
	}

	/// The vtable `owner` points at first, which must be of this ABI: only its number is read
	/// before that matches, since another ABI's vtable may be shorter.
	@inlinable static func vtable(_ owner: UnsafeMutableRawPointer) -> std_vtable {
		let vtable = owner.load(as: UnsafeRawPointer.self)
		let abi = vtable.load(as: Swift.UInt32.self)
		guard abi == Swift.UInt32(STD_ABI) else {
			fatalError("a buffer's owner is of std ABI \(abi), not \(STD_ABI)")
		}
		return vtable.load(as: std_vtable.self)
	}
}

/// Text to intern permanently in each receiving library.
public struct StaticStr: Swift.Sendable {
	public let value: Swift.String

	@inlinable public init(_ text: Swift.String) {
		value = text
	}
}

/// A snapshot to intern permanently in each receiving library.
public struct StaticBytes: Swift.Sendable {
	public let value: Bytes

	@inlinable public init(_ bytes: some Swift.Sequence<Swift.UInt8>) {
		value = Bytes(bytes)
	}
}
