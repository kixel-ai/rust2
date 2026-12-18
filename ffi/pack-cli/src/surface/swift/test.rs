use super::*;

#[test]
fn access_accessors_and_conditions() {
	let source = r###"
import Foundation
#if compiler(>=6.4)
extension C: Equatable {}
#endif
#if canImport(FoundationEssentials)
import FoundationEssentials
#endif
@usableFromInline enum Native {
	static func check() {}
}
public struct Bytes: Hashable {
	@usableFromInline var storage: Data
	@inlinable public var count: Int {
		storage.count
	}
	@inlinable public subscript(i: Int) -> UInt8 {
		get { storage[i] }
		set { storage[i] = newValue }
	}
	@inlinable public init(_ s: String) {
		self.storage = Data("\(s) }".utf8)
	}
	deinit {}
}
public protocol Reader {
	var position: Int { get set } // cursor
	mutating func read() throws -> Int
}
public enum Bound {
	case unbounded
	case included(Int)
}
public typealias Count = Swift.UInt64
@inlinable nonisolated(nonsending) public func later() async throws -> Int {
	0
}
extension Bound {
	func hidden() {}
}
"###;
	assert_eq!(
		outline(source).unwrap(),
		r###"#if compiler(>=6.4)
extension C: Equatable {}
#endif
public struct Bytes: Hashable {
	@inlinable public var count: Int { get }
	@inlinable public subscript(i: Int) -> UInt8 { get set }
	@inlinable public init(_ s: String)
}
public protocol Reader {
	var position: Int { get set }
	mutating func read() throws -> Int
}
public enum Bound {
	case unbounded
	case included(Int)
}
public typealias Count = Swift.UInt64
@inlinable nonisolated(nonsending) public func later() async throws -> Int
"###
	);
}
