// The runtime every generated Swift file includes, after `Native` names the export's C
// types and functions: the handles classes own, the arena a call lowers its values into,
// bytes and text across the C ABI, and the signal a future parks on. The types it converts,
// such as `Bytes`, are rust2-std's, in `std.swift`, which every export shares. Each helper
// that returns what its body does takes a noncopyable result, an object's struct.

extension Native {
	/// `file` as the reader C lends Rust during `body`: boxed as itself, and written back
	/// once `body` returns, so a value type's reads and seeks stay.
	static func reader<R: SeekableReader, T: ~Copyable>(
		_ file: inout R, _ body: (CForeignReader) throws -> T
	) rethrows -> T {
		var boxed: any SeekableReader = file
		defer { file = boxed as! R }
		return try withUnsafeMutablePointer(to: &boxed) { try body(reader(UnsafeMutableRawPointer($0))) }
	}

	/// The reader C lends Rust of the boxed reader at `data`. Apart from `reader`, which is
	/// generic, since a C function captures no generic context.
	static func reader(_ data: UnsafeMutableRawPointer) -> CForeignReader {
				CForeignReader(
					read: { data, buf, len, n, err in
						let file = data!.assumingMemoryBound(to: (any SeekableReader).self)
						do {
							n!.pointee = try file.pointee.read(into: UnsafeMutableRawBufferPointer(start: buf, count: len))
							return true
						} catch {
							err!.pointee = Native.owned("\(error)")
							return false
						}
					},
					seek: { data, whence, offset, position, err in
						let file = data!.assumingMemoryBound(to: (any SeekableReader).self)
						// From the start, the offset's bits are unsigned, past what an Int64 holds.
						if whence == 0 && offset < 0 {
							do {
								position!.pointee = try file.pointee.seek(start: Swift.UInt64(bitPattern: offset))
								return true
							} catch {
								err!.pointee = Native.owned("\(error)")
								return false
							}
						}
						let origin: SeekOrigin
						switch whence {
						case 0: origin = .start
						case 1: origin = .current
						default: origin = .end
						}
						do {
							position!.pointee = try file.pointee.seek(offset: offset, from: origin)
							return true
						} catch {
							err!.pointee = Native.owned("\(error)")
							return false
						}
					},
					data: data)
	}

	/// `text` in a buffer Rust owns, as what a closure returns or throws.
	static func owned(_ text: Swift.String) -> Buf {
		view(text) { copy($0) }
	}
	/// Checked before any other call: a Swift file and a library from different builds
	/// must not mix.
	static let checked: Bool = {
		if !contract() {
			fatalError("\(file) and the library are from different builds")
		}
		if !stdAbi() {
			fatalError("\(file) and the library use different std ABIs")
		}
		return true
	}()

	@inline(__always)
	static func check() {
		_ = checked
	}

	/// A non-null pointer for empty bytes, which C reads as present, unlike a null one.
	nonisolated(unsafe) static let empty: UnsafeMutablePointer<UInt8> = {
		let empty = UnsafeMutablePointer<UInt8>.allocate(capacity: 1)
		empty.initialize(to: 0)
		return empty
	}()

	static var none: Buf { Buf(ptr: nil, len: 0, owner: nil) }

	/// `bytes` as a view C reads during `body`, without a copy. `Data`'s closure returns
	/// only a copyable result, so `body`'s leaves through an optional.
	@inline(__always)
	static func view<R: ~Copyable>(_ bytes: Bytes, _ body: (Buf) throws -> R) rethrows -> R {
		var result: R? = nil
		try bytes.unsafeStorage.withUnsafeBytes { raw in
			result = try body(view(raw))
		}
		return result.take()!
	}

	@inline(__always)
	static func view<R: ~Copyable>(_ bytes: Bytes?, _ body: (Buf) throws -> R) rethrows -> R {
		guard let bytes else { return try body(none) }
		return try view(bytes, body)
	}

	/// `span` as a view C reads during `body`, without a copy.
	@inline(__always)
	static func view<R: ~Copyable>(_ span: borrowing Swift.Span<Swift.UInt8>, _ body: (Buf) throws -> R) rethrows -> R {
		try span.withUnsafeBytes { raw in try body(view(raw)) }
	}

	@inline(__always)
	static func view<R: ~Copyable>(_ span: borrowing Swift.Span<Swift.UInt8>?, _ body: (Buf) throws -> R) rethrows -> R {
		switch span {
		case .some(let span): return try view(span, body)
		case .none: return try body(none)
		}
	}

	/// `span` as the array `make` makes of its items, which C reads during `body` without a
	/// copy: never null, so no items read as present.
	@inline(__always)
	static func view<T, L, R: ~Copyable>(
		_ span: borrowing Swift.Span<T>, _ make: (UnsafePointer<T>?, Int, UnsafeMutableRawPointer?) -> L,
		_ body: (L) throws -> R
	) rethrows -> R {
		try span.withUnsafeBufferPointer { items in
			let ptr = items.baseAddress ?? UnsafePointer(bitPattern: Swift.MemoryLayout<T>.alignment)!
			return try body(make(ptr, items.count, nil))
		}
	}

	@inline(__always)
	static func view<T, L, R: ~Copyable>(
		_ span: borrowing Swift.Span<T>?, _ make: (UnsafePointer<T>?, Int, UnsafeMutableRawPointer?) -> L,
		_ body: (L) throws -> R
	) rethrows -> R {
		switch span {
		case .some(let span): return try view(span, make, body)
		case .none: return try body(make(nil, 0, nil))
		}
	}

	/// As the span's, of an array's items.
	@inline(__always)
	static func view<T, L, R: ~Copyable>(
		_ items: [T], _ make: (UnsafePointer<T>?, Int, UnsafeMutableRawPointer?) -> L,
		_ body: (L) throws -> R
	) rethrows -> R {
		var result: R? = nil
		try items.withUnsafeBufferPointer { items in
			let ptr = items.baseAddress ?? UnsafePointer(bitPattern: Swift.MemoryLayout<T>.alignment)!
			result = try body(make(ptr, items.count, nil))
		}
		return result.take()!
	}

	/// `text`'s UTF-8 as a view C reads during `body`, without a copy for a native string.
	@inline(__always)
	static func view<R: ~Copyable>(_ text: Swift.String, _ body: (Buf) throws -> R) rethrows -> R {
		var text = text
		var result: R? = nil
		try text.withUTF8 { utf8 in
			result = try body(view(UnsafeRawBufferPointer(utf8)))
		}
		return result.take()!
	}

	@inline(__always)
	static func view<R: ~Copyable>(_ text: Swift.String?, _ body: (Buf) throws -> R) rethrows -> R {
		guard let text else { return try body(none) }
		return try view(text, body)
	}

	/// A view of `raw`, never null, so empty bytes read as present.
	@inline(__always)
	static func view(_ raw: UnsafeRawBufferPointer) -> Buf {
		Buf(
			ptr: raw.baseAddress?.assumingMemoryBound(to: UInt8.self) ?? UnsafePointer(empty), len: raw.count,
			owner: nil)
	}

	/// Bytes Rust returned, lent to `Bytes` without a copy and freed with the last one.
	static func bytes(_ buf: Buf) -> Bytes {
		Bytes(owner: _BufOwner(unsafeBuf: buf))
	}

	static func bytes(option buf: Buf) -> Bytes? {
		buf.ptr == nil ? nil : bytes(buf)
	}

	/// `bytes` as a buffer Rust takes during `body`: a second owner of Rust's own, or a view
	/// of Swift's, which Rust copies.
	@inline(__always)
	static func take<R: ~Copyable>(_ bytes: Bytes, _ body: (Buf) throws -> R) rethrows -> R {
		guard let owner = bytes.unsafeOwner, !bytes.isEmpty else { return try view(bytes, body) }
		return try body(bytes.unsafeStorage.withUnsafeBytes { owner.unsafeShare($0) })
	}

	@inline(__always)
	static func take<R: ~Copyable>(_ bytes: Bytes?, _ body: (Buf) throws -> R) rethrows -> R {
		guard let bytes else { return try body(none) }
		return try take(bytes, body)
	}

	/// Text Rust takes during `body`: a view, which Rust copies.
	@inline(__always)
	static func take<R: ~Copyable>(_ text: Swift.String, _ body: (Buf) throws -> R) rethrows -> R {
		try view(text, body)
	}

	@inline(__always)
	static func take<R: ~Copyable>(_ text: Swift.String?, _ body: (Buf) throws -> R) rethrows -> R {
		try view(text, body)
	}

	/// A path Rust takes during `body`, as its bytes are.
	@inline(__always)
	static func take<R: ~Copyable>(_ path: PathBuf, _ body: (Buf) throws -> R) rethrows -> R {
		try take(path.bytes, body)
	}

	@inline(__always)
	static func take<R: ~Copyable>(_ path: PathBuf?, _ body: (Buf) throws -> R) rethrows -> R {
		try take(path?.bytes, body)
	}

	/// Bytes C lends a callback for its call, copied.
	static func bytes(lent buf: Buf) -> Bytes {
		buf.len == 0 ? Bytes() : Bytes(Data(bytes: buf.ptr!, count: buf.len))
	}

	static func bytes(lentOption buf: Buf) -> Bytes? {
		buf.ptr == nil ? nil : bytes(lent: buf)
	}

	/// Text Rust returned, copied, then freed.
	static func string(_ buf: Buf) -> Swift.String {
		defer { free(buf) }
		return string(lent: buf)
	}

	static func string(option buf: Buf) -> Swift.String? {
		buf.ptr == nil ? nil : string(buf)
	}

	/// Text C lends a callback for its call, which Rust made UTF-8, copied.
	static func string(lent buf: Buf) -> Swift.String {
		Swift.String(decoding: UnsafeBufferPointer(start: buf.ptr, count: buf.len), as: UTF8.self)
	}

	static func string(lentOption buf: Buf) -> Swift.String? {
		buf.ptr == nil ? nil : string(lent: buf)
	}

	/// A path Rust returned, its buffer shared as `Bytes` share it.
	static func path(_ buf: Buf) -> PathBuf {
		PathBuf(bytes: bytes(buf))
	}

	static func path(option buf: Buf) -> PathBuf? {
		buf.ptr == nil ? nil : path(buf)
	}

	/// A path C lends a callback for its call, copied.
	static func path(lent buf: Buf) -> PathBuf {
		PathBuf(bytes: bytes(lent: buf))
	}

	static func path(lentOption buf: Buf) -> PathBuf? {
		buf.ptr == nil ? nil : path(lent: buf)
	}

	/// `path`'s bytes in a buffer Rust owns, as what a closure returns.
	static func owned(_ path: PathBuf) -> Buf {
		view(path.bytes) { copy($0) }
	}

	static func scalar(_ code: UInt32) -> Unicode.Scalar {
		guard let scalar = Unicode.Scalar(code) else {
			fatalError("a char is not a Unicode scalar")
		}
		return scalar
	}

	static func u128(_ value: U128) -> CU128 {
		CU128(lo: value.low, hi: value.high)
	}

	static func u128(_ value: CU128) -> U128 {
		U128(high: value.hi, low: value.lo)
	}

	/// An `i128`'s two's complement bits, which C passes as a `u128`'s.
	static func i128(_ value: I128) -> CU128 {
		CU128(lo: value.low, hi: Swift.UInt64(bitPattern: value.high))
	}

	static func i128(_ value: CU128) -> I128 {
		I128(high: Swift.Int64(bitPattern: value.hi), low: value.lo)
	}

	static func duration(_ value: RustDuration) -> CDuration {
		CDuration(secs: value.secs, nanos: value.nanos)
	}

	static func duration(_ value: CDuration) -> RustDuration {
		RustDuration(unsafeC: value)
	}

	// Each address as its C struct, in network order, and back: every value of either
	// is one of the other.

	static func addr(_ ip: Ipv4Addr) -> CIpv4Addr {
		var c = CIpv4Addr()
		withUnsafeMutableBytes(of: &c.octets) { $0.storeBytes(of: ip.bits.bigEndian, as: UInt32.self) }
		return c
	}

	static func addr(_ c: CIpv4Addr) -> Ipv4Addr {
		Ipv4Addr(bits: UInt32(bigEndian: withUnsafeBytes(of: c.octets) { $0.loadUnaligned(as: UInt32.self) }))
	}

	static func addr(_ ip: Ipv6Addr) -> CIpv6Addr {
		var c = CIpv6Addr()
		withUnsafeMutableBytes(of: &c.octets) { octets in
			octets.storeBytes(of: ip.bits.high.bigEndian, as: UInt64.self)
			octets.storeBytes(of: ip.bits.low.bigEndian, toByteOffset: 8, as: UInt64.self)
		}
		return c
	}

	static func addr(_ c: CIpv6Addr) -> Ipv6Addr {
		withUnsafeBytes(of: c.octets) { octets in
			Ipv6Addr(
				bits: U128(
					high: UInt64(bigEndian: octets.loadUnaligned(as: UInt64.self)),
					low: UInt64(bigEndian: octets.loadUnaligned(fromByteOffset: 8, as: UInt64.self))))
		}
	}

	static func addr(_ ip: IpAddr) -> CIpAddr {
		var c = CIpAddr()
		switch ip {
		case .v4(let ip): c.ip.v4 = addr(ip)
		case .v6(let ip):
			c.v6 = true
			c.ip.v6 = addr(ip)
		}
		return c
	}

	static func addr(_ c: CIpAddr) -> IpAddr {
		c.v6 ? .v6(addr(c.ip.v6)) : .v4(addr(c.ip.v4))
	}

	static func addr(_ addr: SocketAddrV4) -> CSocketAddrV4 {
		CSocketAddrV4(ip: Native.addr(addr.ip), port: addr.port)
	}

	static func addr(_ c: CSocketAddrV4) -> SocketAddrV4 {
		SocketAddrV4(ip: addr(c.ip), port: c.port)
	}

	static func addr(_ addr: SocketAddrV6) -> CSocketAddrV6 {
		CSocketAddrV6(ip: Native.addr(addr.ip), port: addr.port, flowinfo: addr.flowinfo, scope_id: addr.scopeId)
	}

	static func addr(_ c: CSocketAddrV6) -> SocketAddrV6 {
		SocketAddrV6(ip: addr(c.ip), port: c.port, flowinfo: c.flowinfo, scopeId: c.scope_id)
	}

	static func addr(_ addr: SocketAddr) -> CSocketAddr {
		var c = CSocketAddr()
		switch addr {
		case .v4(let addr): c.addr.v4 = Native.addr(addr)
		case .v6(let addr):
			c.v6 = true
			c.addr.v6 = Native.addr(addr)
		}
		return c
	}

	static func addr(_ c: CSocketAddr) -> SocketAddr {
		c.v6 ? .v6(addr(c.addr.v6)) : .v4(addr(c.addr.v4))
	}

	/// The C array Rust returned, as its items each lifted by `lift`, which takes what
	/// each holds; `free` then frees the array alone.
	static func list<C, T>(_ ptr: UnsafePointer<C>?, _ len: Int, _ lift: (C) throws -> T) rethrows -> [T] {
		guard let ptr else { return [] }
		return try UnsafeBufferPointer(start: ptr, count: len).map(lift)
	}

	/// As `list`, of a hash map's pairs, as a `Dictionary`. Rust's keys are distinct, and
	/// Swift compares the keys it holds natively as Rust's `Eq` does, so none merge.
	static func map<C, K: Swift.Hashable, V>(
		_ ptr: UnsafePointer<C>?, _ len: Int, _ lift: (C) throws -> (K, V)
	) rethrows -> [K: V] {
		var map = [K: V](minimumCapacity: len)
		for i in 0..<len {
			let (key, value) = try lift(ptr![i])
			map[key] = value
		}
		return map
	}

	/// As `map`, of a hash set's keys, as a `Set`.
	static func set<C, K: Swift.Hashable>(
		_ ptr: UnsafePointer<C>?, _ len: Int, _ lift: (C) throws -> K
	) rethrows -> Swift.Set<K> {
		var set = Swift.Set<K>(minimumCapacity: len)
		for i in 0..<len {
			set.insert(try lift(ptr![i]))
		}
		return set
	}

	/// The C array of numbers Rust returned, copied whole.
	static func block<T>(_ ptr: UnsafePointer<T>?, _ len: Int) -> [T] {
		guard let ptr else { return [] }
		return Array(UnsafeBufferPointer(start: ptr, count: len))
	}

	/// As `list`, of items Swift cannot copy.
	static func unique<C, T: ~Copyable>(
		_ ptr: UnsafePointer<C>?, _ len: Int, _ lift: (C) throws -> T
	) rethrows -> UniqueArray<T> {
		var items = UniqueArray<T>(minimumCapacity: len)
		for i in 0..<len {
			items.append(try lift(ptr![i]))
		}
		return items
	}

	/// `some` of what `value` holds, borrowed, or else `none`: `Optional.map` takes only a
	/// copyable value.
	@inline(__always)
	static func option<T: ~Copyable, C>(_ value: borrowing T?, _ some: (borrowing T) throws -> C, _ none: C) rethrows -> C {
		switch value {
		case .some(let value): return try some(value)
		case .none: return none
		}
	}

	/// As `option`, of an `Option` inside another.
	@inline(__always)
	static func option<T: ~Copyable, C>(_ value: borrowing Option<T>, _ some: (borrowing T) throws -> C, _ none: C) rethrows -> C {
		switch value {
		case .some(let value): return try some(value)
		case .none: return none
		}
	}

	/// `ok` of the value `result` holds, borrowed, or `err` of its error.
	@inline(__always)
	static func result<T: ~Copyable, E: ~Copyable, C>(
		_ result: borrowing RustResult<T, E>, _ ok: (borrowing T) throws -> C, _ err: (borrowing E) throws -> C
	) rethrows -> C {
		switch result {
		case .ok(let value): return try ok(value)
		case .err(let error): return try err(error)
		}
	}

	/// A handle a class owns, or is lent for a call: each call holds it, so `close`, once
	/// a call moves its value out or a lend ends, frees it only once no call does, and a
	/// call after `close` traps. A struct needs none of this: Swift's compiler orders every
	/// call before its move or the end of its lend.
	///
	/// Once calls contend for a handle's count, each holds it in a slot of `slots` instead,
	/// so threads sharing a handle write nothing in common. A close claims it closed first,
	/// then counts each hold it finds there, which lets go through the count, so the last
	/// to let go frees it: ffi/tests/hold.rs models this under loom.
	struct Handle {
		let raw: OpaquePointer?
		/// The holds, one for the owner until closed and one per call, shifted past a bit
		/// set once closed and one set once calls contended for them, after which they hold
		/// it in `slots`: one word, so a call reads all three at once, and below `held` only
		/// once no hold is left.
		let state: UnsafeMutablePointer<Int>
		/// Null for a handle Rust lends, which it frees itself.
		let free: (@convention(c) (OpaquePointer?) -> Void)?
		let type: StaticString

		static var closed: Int { 1 }
		static var bias: Int { 2 }
		static var held: Int { 4 }
		/// Set in a slot whose hold a close counted.
		static var revoked: Int { 1 }
		/// A cache line of rows to a column, which the thread's stack picks, and a row per
		/// handle, with a line between columns: two threads in one column, or two handles in
		/// one row on one thread, use the count.
		static var rowBits: Int { 3 }
		static var columnBits: Int { 8 }
		static var stride: Int { 2 << rowBits }
		/// Only ever touched atomically.
		nonisolated(unsafe) static let slots: UnsafeMutablePointer<Int> = {
			let count = stride << columnBits
			return UnsafeMutableRawPointer.allocate(byteCount: count * Swift.MemoryLayout<Int>.stride, alignment: 64)
				.initializeMemory(as: Int.self, repeating: 0, count: count)
		}()

		init(_ raw: OpaquePointer?, _ free: (@convention(c) (OpaquePointer?) -> Void)?, _ type: StaticString) {
			self.raw = raw
			self.free = free
			self.type = type
			state = UnsafeMutablePointer<Int>.allocate(capacity: 1)
			state.initialize(to: Handle.held)
		}

		/// What a slot holds for this handle: its state's address, which no other live
		/// handle has, and whose low bit is clear for `revoked`.
		private var key: Int { Int(bitPattern: state) }

		/// This handle's row of `slots`.
		private var row: Int {
			let hash = (UInt64(UInt(bitPattern: key)) >> 4) &* 0x9E37_79B9_7F4A_7C15
			return Int(truncatingIfNeeded: hash >> UInt64(64 - Handle.rowBits))
		}

		/// Hold it for a call, until `release` takes what this returns. Traps once closed.
		func hold() -> Int {
			guard let slot = held() else {
				closed()
			}
			return slot
		}

		/// Trap for a call of a closed handle: out of line, so a caller's inlined call stays
		/// small enough to inline.
		@inline(never)
		func closed() -> Never {
			fatalError("\(type) is closed")
		}

		/// The error a call of `what` throws once it is closed, out of line as `closed` is.
		@inline(never)
		func closed(_ what: StaticString) -> CheckError {
			CheckError(function: "\(what)", message: "\(type) is closed")
		}

		/// Hold it for a call, until `release` takes what this returns, unless it is closed.
		@inline(__always)
		func held() -> Int? {
			let n = load(state)
			if n & (Handle.closed | Handle.bias) == 0 && swap(state, n, n + Handle.held) == n {
				return -1
			}
			return contend()
		}

		/// What `listed` returns when the table's slot was taken, so the call holds the count.
		private static let unlisted = -2

		/// Hold it in this thread's slot of `slots`: the slot, `unlisted` if another handle
		/// or thread has it, or nil once closed.
		@inline(never)
		private func listed() -> Int? {
			var here = 0
			let stack = withUnsafeMutablePointer(to: &here) { UInt64(UInt(bitPattern: $0)) }
			let hash = (stack >> 16) &* 0x9E37_79B9_7F4A_7C15
			let slot = Int(truncatingIfNeeded: hash >> UInt64(64 - Handle.columnBits)) * Handle.stride + row
			if swapSC(Handle.slots + slot, 0, key) != 0 {
				return Handle.unlisted
			}
			if loadSC(state) & Handle.closed == 0 {
				return slot
			}
			// A close claimed it meanwhile, and may have counted this hold.
			if swapSC(Handle.slots + slot, key, 0) != key {
				storeSC(Handle.slots + slot, 0)
				release(-1)
			}
			return nil
		}

		/// `held` once calls contend for it: in the table, unless another handle or thread
		/// has its slot, then in the count, after which later calls go to the table.
		@inline(never)
		private func contend() -> Int? {
			if load(state) & Handle.bias != 0 {
				let slot = listed()
				if slot != Handle.unlisted {
					return slot
				}
			}
			var n = load(state)
			while true {
				if n & Handle.closed != 0 {
					return nil
				}
				let seen = swap(state, n, n + Handle.held)
				if seen == n {
					n += Handle.held
					break
				}
				n = seen
			}
			while n & Handle.bias == 0 {
				let seen = swap(state, n, n | Handle.bias)
				if seen == n {
					break
				}
				n = seen
			}
			return -1
		}

		@inline(__always)
		func release(_ slot: Int) {
			if slot >= 0 {
				release(listed: slot)
			} else if add(state, -Handle.held) < Handle.held {
				freed()
			}
		}

		/// `release` of a hold in `slots`, out of line, as `closed` is.
		@inline(never)
		func release(listed slot: Int) {
			if exchange(Handle.slots + slot, 0) != key && add(state, -Handle.held) < Handle.held {
				freed()
			}
		}

		/// Free it once its last hold lets go: out of line, as `closed` is.
		@inline(never)
		func freed() {
			free?(raw)
		}

		/// Run `body` with the raw handle, held until it returns.
		@inline(__always)
		func with<R: ~Copyable>(_ body: (OpaquePointer?) throws -> R) rethrows -> R {
			let slot = hold()
			defer { release(slot) }
			return try body(raw)
		}

		/// Run `body` with the raw handle, held until it returns, or throw for a call of
		/// `what` if it is closed.
		@inline(__always)
		func with<R: ~Copyable>(_ what: StaticString, _ body: (OpaquePointer?) throws -> R) throws -> R {
			guard let slot = held() else {
				throw closed(what)
			}
			defer { release(slot) }
			return try body(raw)
		}

		func close() {
			var n = load(state)
			while true {
				if n & Handle.closed != 0 {
					return
				}
				let seen = swapSC(state, n, n | Handle.closed)
				if seen == n {
					break
				}
				n = seen
			}
			// Claimed closed, so each call holding it in the table did so before: count them.
			if n & Handle.bias != 0 {
				var slot = row
				while slot < Handle.stride << Handle.columnBits {
					if loadSC(Handle.slots + slot) == key {
						_ = add(state, Handle.held)
						if swapSC(Handle.slots + slot, key, key | Handle.revoked) != key {
							_ = add(state, -Handle.held)
						}
					}
					slot += Handle.stride
				}
			}
			release(-1)
		}

		/// End a lend, closing the handle, which Rust frees next: a call still holding it
		/// would reach the freed handle, so it traps, as Rust's own check does once a call
		/// borrowed.
		func end() {
			close()
			if load(state) & ~Handle.bias != Handle.closed {
				fatalError("\(type): a call still holds it when its lend ends")
			}
		}

		/// Close it, for its owner's `deinit`, when no call can hold it.
		func drop() {
			close()
			state.deallocate()
		}
	}

	/// Run `body` with the raw handle of `handle`, or null for none, held until it returns.
	@inline(__always)
	static func with<R: ~Copyable>(_ handle: Handle?, _ body: (OpaquePointer?) throws -> R) rethrows -> R {
		guard let handle else { return try body(nil) }
		return try handle.with(body)
	}

	/// As `with`, throwing for a call of `what` if `handle` is closed.
	@inline(__always)
	static func with<R: ~Copyable>(
		_ what: StaticString, _ handle: Handle?, _ body: (OpaquePointer?) throws -> R
	) throws -> R {
		guard let handle else { return try body(nil) }
		return try handle.with(what, body)
	}

	/// What a call of `what` lowers nested values into, kept until it returns: copied
	/// bytes, arrays, and the handles it holds.
	final class Arena {
		private var blocks: [UnsafeMutableRawPointer] = []
		private var held: [(Handle, Int)] = []
		/// Each buffer given Rust to take, which the call frees unless it reached C.
		private var given: [Buf] = []
		/// Second owners borrowed by C, including elements of nested lists.
		private var shared: [Buf] = []
		private var reached = false
		private let what: StaticString

		init(_ what: StaticString) {
			self.what = what
		}

		/// Writeback frees old receiver fields. Views and array elements borrow
		/// a second owner until arena cleanup.
		enum Mode { case receiver, argument, element }
		var mode = Mode.receiver

		func copy(_ bytes: UnsafeRawBufferPointer) -> Buf {
			guard bytes.count > 0 else {
				return Buf(ptr: UnsafePointer(empty), len: 0, owner: nil)
			}
			let block = UnsafeMutableRawPointer.allocate(byteCount: bytes.count, alignment: 1)
			block.copyMemory(from: bytes.baseAddress!, byteCount: bytes.count)
			blocks.append(block)
			return Buf(ptr: block.assumingMemoryBound(to: UInt8.self), len: bytes.count, owner: nil)
		}

		/// Share Rust storage for immutable bytes and copy receiver views.
		func buf(_ bytes: Bytes) -> Buf {
			bytes.unsafeStorage.withUnsafeBytes { raw in
				if mode != .receiver, let owner = bytes.unsafeOwner, raw.count > 0 {
					let buf = owner.unsafeShare(raw)
					if mode == .argument { return give(buf) }
					shared.append(buf)
					return buf
				}
				guard mode == .argument else { return copy(raw) }
				return give(Native.copy(view(raw)))
			}
		}

		func buf(_ text: Swift.String) -> Buf {
			var text = text
			return text.withUTF8 { utf8 in
				guard mode == .argument else { return copy(UnsafeRawBufferPointer(utf8)) }
				return give(Native.copy(view(UnsafeRawBufferPointer(utf8))))
			}
		}

		func buf(_ path: PathBuf) -> Buf {
			buf(path.bytes)
		}

		func buf(_ path: PathBuf?) -> Buf {
			buf(path?.bytes)
		}

		private func give(_ buf: Buf) -> Buf {
			given.append(buf)
			return buf
		}

		/// `result`, what the call's C function returned: it ran, so Rust owns every buffer
		/// given, taken or freed as the call was refused.
		@inline(__always)
		func ran<T>(_ result: T) -> T {
			reached = true
			return result
		}

		func buf(_ bytes: Bytes?) -> Buf {
			bytes.map { buf($0) } ?? none
		}

		func buf(_ text: Swift.String?) -> Buf {
			text.map { buf($0) } ?? none
		}

		/// The handle of a `Copy` object, which nothing closes, held until the call returns.
		func hold(_ handle: Handle) -> OpaquePointer? {
			held.append((handle, handle.hold()))
			return handle.raw
		}

		func hold(_ handle: Handle?) -> OpaquePointer? {
			handle.map { hold($0) } ?? nil
		}

		/// The handle of an object a move may have closed, held until the call returns, or
		/// a throw for the call if it is closed.
		func held(_ handle: Handle) throws -> OpaquePointer? {
			guard let slot = handle.held() else {
				throw handle.closed(what)
			}
			held.append((handle, slot))
			return handle.raw
		}

		func held(_ handle: Handle?) throws -> OpaquePointer? {
			try handle.map { try held($0) } ?? nil
		}

		/// Memory for `count` items, freed once the call returns: none for no items, whose
		/// pointer is aligned and never null.
		private func room<T>(_ count: Int) -> UnsafeMutablePointer<T> {
			guard count > 0 else {
				return UnsafeMutablePointer(bitPattern: Swift.MemoryLayout<T>.alignment)!
			}
			let array = UnsafeMutablePointer<T>.allocate(capacity: count)
			blocks.append(UnsafeMutableRawPointer(array))
			return array
		}

		/// `items` as a C array, each lowered by `lower`: never null, so an empty one is
		/// told apart from a missing one. A `Dictionary`'s are its pairs, and a `Set`'s its keys.
		func list<Items: Swift.Collection, C>(
			_ items: Items, _ lower: (Items.Element) throws -> C
		) rethrows -> (UnsafePointer<C>, Int) {
			let array: UnsafeMutablePointer<C> = room(items.count)
			// Rust only reads an array's items.
			let previous = mode
			mode = .element
			defer { mode = previous }
			for (i, item) in items.enumerated() {
				(array + i).initialize(to: try lower(item))
			}
			return (UnsafePointer(array), items.count)
		}

		/// `items`, numbers, as a C array copied whole: never null, as `list`'s.
		func block<T>(_ items: [T]) -> (UnsafePointer<T>, Int) {
			let array: UnsafeMutablePointer<T> = room(items.count)
			_ = UnsafeMutableBufferPointer(start: array, count: items.count).initialize(from: items)
			return (UnsafePointer(array), items.count)
		}

		/// As `list`, of items Swift cannot copy, each borrowed.
		func unique<T: ~Copyable, C>(
			_ items: borrowing UniqueArray<T>, _ lower: (borrowing T) throws -> C
		) rethrows -> (UnsafePointer<C>, Int) {
			let array: UnsafeMutablePointer<C> = room(items.count)
			// Rust only reads an array's items.
			let previous = mode
			mode = .element
			defer { mode = previous }
			for i in 0..<items.count {
				(array + i).initialize(to: try lower(items[i]))
			}
			return (UnsafePointer(array), items.count)
		}

		/// Release what the call held, once it returns, and, if a lowering threw before the
		/// call reached C, each buffer given Rust.
		func finish() {
			for (handle, slot) in held {
				handle.release(slot)
			}
			for buf in shared {
				Native.free(buf)
			}
			if !reached {
				for buf in given {
					Native.free(buf)
				}
			}
			for block in blocks {
				block.deallocate()
			}
		}
	}

	/// An array C passes, lowered into `arena`.
	@inline(__always)
	static func vec<C, V>(
		_ list: (UnsafePointer<C>, Int), _ make: (UnsafePointer<C>?, Int, UnsafeMutableRawPointer?) -> V
	) -> V {
		make(list.0, list.1, nil)
	}

	/// What Rust holds of a Swift value: a callback's implementation, or a waker's closure.
	final class Box<T> {
		let value: T

		init(_ value: T) {
			self.value = value
		}

		static func unbox(_ data: UnsafeMutableRawPointer?) -> T {
			Unmanaged<Box<T>>.fromOpaque(data!).takeUnretainedValue().value
		}

		static func release(_ data: UnsafeMutableRawPointer?) {
			Unmanaged<Box<T>>.fromOpaque(data!).release()
		}

		/// `value`, retained until Rust releases it.
		static func give(_ value: T) -> UnsafeMutableRawPointer {
			Unmanaged.passRetained(Box(value)).toOpaque()
		}
	}

	/// `wake` as a waker Rust holds until it drops it, calling it from any thread.
	static func waker(_ wake: @escaping @Sendable () -> Void) -> CWaker {
		CWaker(
			wake: { data in Box<@Sendable () -> Void>.unbox(data)() },
			drop: { data in Box<@Sendable () -> Void>.release(data) },
			data: Box.give(wake))
	}

	/// `body` as the future Rust polls: its first poll starts it in a task of its own,
	/// which Rust's free cancels, and the waker of the latest poll is woken once it returns.
	static func future(_ body: @escaping @Sendable () async -> Void) -> CForeignFuture {
		CForeignFuture(
			poll: { data, waker in Box<Pollable>.unbox(data).poll(waker) },
			free: { data in
				Box<Pollable>.unbox(data).cancel()
				Box<Pollable>.release(data)
			},
			data: Box.give(Pollable(body)))
	}

	/// What the task of a future of a value returned, until its ready poll sets it in the
	/// slot Rust lent: written by the task before the future reads as done.
	final class Held<T: ~Copyable>: @unchecked Sendable {
		var value: T?

		init() {
			value = nil
		}
	}

	/// A future of a value Rust polls: its task, and what sets the value it returned in the
	/// slot of a ready poll.
	final class Slotted: @unchecked Sendable {
		let pollable: Pollable
		let deliver: (OpaquePointer?) -> Void

		init(_ pollable: Pollable, _ deliver: @escaping (OpaquePointer?) -> Void) {
			self.pollable = pollable
			self.deliver = deliver
		}
	}

	/// `body` as the data of a future of a value Rust polls, run as `future` runs it, which
	/// `pollSlot` polls and `freeSlot` frees: once it returns, the ready poll hands its value
	/// to `set`, with the slot that poll was lent, which sets it there before the poll returns.
	/// What `set` throws traps, as nothing awaits the poll to throw to.
	static func slotted<T: ~Copyable>(
		_ body: @escaping @Sendable () async -> T, _ set: @escaping (OpaquePointer?, consuming T) throws -> Void
	) -> UnsafeMutableRawPointer {
		let held = Held<T>()
		let pollable = Pollable { held.value = await body() }
		return Box.give(Slotted(pollable) { slot in try! set(slot, held.value.take()!) })
	}

	/// A poll of the future of a value `data` holds, which `slotted` made.
	static func pollSlot(_ data: UnsafeMutableRawPointer?, _ waker: CWaker, _ slot: OpaquePointer?) -> Swift.Bool {
		let slotted = Box<Slotted>.unbox(data)
		guard slotted.pollable.poll(waker) else { return false }
		slotted.deliver(slot)
		return true
	}

	/// The free of the future of a value `data` holds, which `slotted` made: it cancels its
	/// task, dropping any value it returned unset.
	static func freeSlot(_ data: UnsafeMutableRawPointer?) {
		Box<Slotted>.unbox(data).pollable.cancel()
		Box<Slotted>.release(data)
	}

	/// A Swift async function Rust polls, from any thread, one poll at a time.
	final class Pollable: @unchecked Sendable {
		private let body: @Sendable () async -> Void
		/// Started by the first poll; polls and the free never overlap, so only they touch it.
		private var task: Task<Void, Never>?
		/// 1 once `body` returned, changed only atomically.
		private let done = UnsafeMutablePointer<Swift.Int>.allocate(capacity: 1)
		/// The latest poll's waker, boxed, or 0: changed only atomically, so whoever takes it
		/// out of the slot drops it.
		private let waker = UnsafeMutablePointer<Swift.Int>.allocate(capacity: 1)

		init(_ body: @escaping @Sendable () async -> Void) {
			self.body = body
			done.initialize(to: 0)
			waker.initialize(to: 0)
		}

		deinit {
			Pollable.drop(exchange(waker, 0))
			done.deallocate()
			waker.deallocate()
		}

		func poll(_ given: CWaker) -> Swift.Bool {
			if load(done) == 1 {
				given.drop?(given.data)
				return true
			}
			Pollable.drop(exchange(waker, Swift.Int(bitPattern: Box.give(given))))
			if task == nil {
				task = Task { [self] in
					// Dropped before it started, as a Rust future dropped unpolled, it never runs.
					guard !Task.isCancelled else { return }
					await body()
					store(done, 1)
					// A poll storing its waker after this sees `done` and takes it back.
					let taken = exchange(waker, 0)
					if taken != 0 {
						let w = Box<CWaker>.unbox(UnsafeMutableRawPointer(bitPattern: taken))
						w.wake?(w.data)
						Pollable.drop(taken)
					}
				}
			}
			if load(done) == 1 {
				Pollable.drop(exchange(waker, 0))
				return true
			}
			return false
		}

		func cancel() {
			task?.cancel()
			Pollable.drop(exchange(waker, 0))
		}

		/// Drop the boxed waker `slot` held, if any.
		private static func drop(_ slot: Swift.Int) {
			guard let data = UnsafeMutableRawPointer(bitPattern: slot) else { return }
			let w = Box<CWaker>.unbox(data)
			Box<CWaker>.release(data)
			w.drop?(w.data)
		}
	}

	/// A waker Rust returned, which Rust drops once Swift lets go of it.
	final class Returned: @unchecked Sendable {
		let raw: CWaker

		init(_ raw: CWaker) {
			self.raw = raw
		}

		deinit {
			raw.drop?(raw.data)
		}
	}

	/// `raw` as a closure waking it through Rust, which holds it until released.
	static func returned(_ raw: CWaker) -> @Sendable () -> Void {
		let owner = Returned(raw)
		return { owner.raw.wake?(owner.raw.data) }
	}

	/// What a future parks on: it latches a wake that lands between a poll that pends and
	/// the park, so the next poll sees it.
	final class Signal: @unchecked Sendable {
		static var idle: Int { 0 }
		static var woken: Int { 1 }
		static var parked: Int { 2 }

		/// Which of those it is, changed only atomically.
		private let state = UnsafeMutablePointer<Swift.Int>.allocate(capacity: 1)
		/// The parked task, written before `state` is `parked` and read after.
		private var parked: UnsafeContinuation<Void, Never>?

		init() {
			state.initialize(to: Signal.idle)
		}

		deinit {
			state.deallocate()
		}

		/// This as a waker: given, holding a reference Rust drops, the first time; lent,
		/// which Rust reuses as the same waker, after.
		func waker(given: Bool) -> CWaker {
			let data = given ? Unmanaged.passRetained(self).toOpaque() : Unmanaged.passUnretained(self).toOpaque()
			return CWaker(
				wake: { data in Unmanaged<Signal>.fromOpaque(data!).takeUnretainedValue().wake() },
				drop: { data in Unmanaged<Signal>.fromOpaque(data!).release() },
				data: data)
		}

		/// Resume the parked task, or else latch the wake for the next park. The task
		/// resumes on its own executor, never inside the wake.
		func wake() {
			if exchange(state, Signal.woken) == Signal.parked {
				parked!.resume()
			}
		}

		/// Forget any wake before the next poll, which sees whatever it was for.
		func reset() {
			store(state, Signal.idle)
		}

		/// Suspend until a wake since `reset`, at once if one already landed.
		nonisolated(nonsending) func park() async {
			await withUnsafeContinuation { (continuation: UnsafeContinuation<Void, Never>) in
				parked = continuation
				if swap(state, Signal.idle, Signal.parked) != Signal.idle {
					continuation.resume()
				}
			}
		}
	}

	/// The call that starts a future and polls it once, whose output, if ready, has the
	/// type `T` names.
	static func start<T: ~Copyable>(_: T.Type, _ call: () throws -> T?) rethrows -> T? {
		try call()
	}

	/// Await the future `raw` an eager call made, unpolled, as `run` does, but take nothing,
	/// even what is ready, if the task is cancelled already, and poll first with no waker.
	nonisolated(nonsending) static func made<T: ~Copyable>(
		_ raw: OpaquePointer?, _ free: @convention(c) (OpaquePointer?) -> Void,
		_ poll: (OpaquePointer?, CWaker) throws -> T?
	) async throws -> T {
		do {
			try Task.checkCancellation()
			if let output = try poll(raw, CWaker(wake: nil, drop: nil, data: nil)) {
				free(raw)
				return output
			}
		} catch {
			free(raw)
			throw error
		}
		return try await run(raw, free, poll)
	}

	/// Await the future `raw`, whose first poll pended: poll it until `poll` returns its
	/// output, then free it. A cancelled task frees it unfinished, which cancels it in Rust
	/// and loses nothing, and throws `CancellationError`.
	nonisolated(nonsending) static func run<T: ~Copyable>(
		_ raw: OpaquePointer?, _ free: @convention(c) (OpaquePointer?) -> Void,
		_ poll: (OpaquePointer?, CWaker) throws -> T?
	) async throws -> T {
		defer { free(raw) }
		let signal = Signal()
		var given = false
		// The handler's operation returns only a copyable result, so it leaves through this.
		var output: T? = nil
		try await withTaskCancellationHandler {
			while true {
				signal.reset()
				try Task.checkCancellation()
				if let ready = try poll(raw, signal.waker(given: !given)) {
					output = consume ready
					return
				}
				given = true
				await signal.park()
			}
		} onCancel: {
			signal.wake()
		}
		return output.take()!
	}
}

/// A checked Rust borrow. Only explicit conversions own storage.
public struct Ref<T: ~Copyable>: @unchecked Sendable {
	let raw: std_ref
	let owner: Native.Loan?

	init(_ raw: std_ref, _ owner: Native.Loan? = nil) {
		self.raw = raw
		self.owner = owner
	}
}

/// A checked exclusive borrow. Rust checks every reborrow against the original lender.
public struct RefMut<T: ~Copyable>: @unchecked Sendable {
	/// A shared reborrow with the same lifetime.
	public let shared: Ref<T>

	init(_ raw: std_ref, _ owner: Native.Loan? = nil) {
		shared = Ref(raw, owner)
	}
}

extension Native {
	final class Loan: @unchecked Sendable {
		let release: () -> Void

		init(_ release: @escaping () -> Void) {
			self.release = release
		}

		deinit {
			release()
		}
	}
}

/// A borrowed Rust error remains checked when caught.
public struct BorrowError<T: Sendable>: Swift.Error {
	public let value: T

	init(value: T) {
		self.value = value
	}
}
