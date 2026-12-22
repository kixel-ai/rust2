// api.swift
public struct Ref<T: ~Copyable>: @unchecked Sendable {}
public struct RefMut<T: ~Copyable>: @unchecked Sendable {
	public let shared: Ref<T>
}
public struct BorrowError<T: Sendable>: Swift.Error {
	public let value: T
}
public enum BoundIsize: Hashable, Sendable {
	case unbounded
	case included(Swift.Int)
	case excluded(Swift.Int)
}
public enum BoundU64: Hashable, Sendable {
	case unbounded
	case included(Swift.UInt64)
	case excluded(Swift.UInt64)
}
public struct BoundsU64: Hashable, Sendable {
	public var start: BoundU64
	public var end: BoundU64
	@inlinable public init(start: BoundU64, end: BoundU64)
}
public struct RangeU32: Hashable, Sendable {
	public var start: Swift.UInt32
	public var end: Swift.UInt32
	@inlinable public init(start: Swift.UInt32, end: Swift.UInt32)
}
public struct RangeU64: Hashable, Sendable {
	public var start: Swift.UInt64
	public var end: Swift.UInt64
	@inlinable public init(start: Swift.UInt64, end: Swift.UInt64)
}
public struct RangeUsize: Hashable, Sendable {
	public var start: Swift.UInt
	public var end: Swift.UInt
	@inlinable public init(start: Swift.UInt, end: Swift.UInt)
}
public struct UniqueFixedArray1<Element: ~Copyable>: ~Copyable {
	public let items: UniqueArray<Element>
	@inlinable public init(_ items: consuming UniqueArray<Element>) throws(CheckError)
}
extension UniqueFixedArray1: Swift.Sendable where Element: Swift.Sendable & ~Copyable {}
public struct FixedArray2<Element>: Swift.RandomAccessCollection, Swift.MutableCollection {
	@inlinable public init(_ items: [Element]) throws(CheckError)
	@inlinable public var items: [Element] { get }
	@inlinable public var startIndex: Swift.Int { get }
	@inlinable public var endIndex: Swift.Int { get }
	@inlinable public subscript(i: Swift.Int) -> Element { get set }
}
extension FixedArray2: Swift.Equatable where Element: Swift.Equatable {}
extension FixedArray2: Swift.Hashable where Element: Swift.Hashable {}
extension FixedArray2: Swift.Sendable where Element: Swift.Sendable {}
public struct FixedArray3<Element>: Swift.RandomAccessCollection, Swift.MutableCollection {
	@inlinable public init(_ items: [Element]) throws(CheckError)
	@inlinable public var items: [Element] { get }
	@inlinable public var startIndex: Swift.Int { get }
	@inlinable public var endIndex: Swift.Int { get }
	@inlinable public subscript(i: Swift.Int) -> Element { get set }
}
extension FixedArray3: Swift.Equatable where Element: Swift.Equatable {}
extension FixedArray3: Swift.Hashable where Element: Swift.Hashable {}
extension FixedArray3: Swift.Sendable where Element: Swift.Sendable {}
@frozen public struct Tuple2<T0: ~Copyable, T1: ~Copyable>: ~Copyable {
	public var _0: T0
	public var _1: T1
	@inlinable public init(_ _0: consuming T0, _ _1: consuming T1)
}
extension Tuple2: Swift.Sendable where T0: Swift.Sendable & ~Copyable, T1: Swift.Sendable & ~Copyable {}
@frozen public struct Tuple3<T0: ~Copyable, T1: ~Copyable, T2: ~Copyable>: ~Copyable {
	public var _0: T0
	public var _1: T1
	public var _2: T2
	@inlinable public init(_ _0: consuming T0, _ _1: consuming T1, _ _2: consuming T2)
}
extension Tuple3: Swift.Sendable where T0: Swift.Sendable & ~Copyable, T1: Swift.Sendable & ~Copyable, T2: Swift.Sendable & ~Copyable {}
@frozen public struct Tuple4<T0: ~Copyable, T1: ~Copyable, T2: ~Copyable, T3: ~Copyable>: ~Copyable {
	public var _0: T0
	public var _1: T1
	public var _2: T2
	public var _3: T3
	@inlinable public init(_ _0: consuming T0, _ _1: consuming T1, _ _2: consuming T2, _ _3: consuming T3)
}
extension Tuple4: Swift.Sendable where T0: Swift.Sendable & ~Copyable, T1: Swift.Sendable & ~Copyable, T2: Swift.Sendable & ~Copyable, T3: Swift.Sendable & ~Copyable {}
public struct ArrayU8x3: Swift.Hashable, Swift.Sendable, Swift.MutableCollection, Swift.RandomAccessCollection {
	@inlinable public init?(_ bytes: some Swift.Collection<Swift.UInt8>)
	@inlinable public var startIndex: Swift.Int { get }
	@inlinable public var endIndex: Swift.Int { get }
	@inlinable public subscript(i: Swift.Int) -> Swift.UInt8 { get set }
	@inlinable public static func == (a: ArrayU8x3, b: ArrayU8x3) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public struct ArrayU8x4: Swift.Hashable, Swift.Sendable, Swift.MutableCollection, Swift.RandomAccessCollection {
	@inlinable public init?(_ bytes: some Swift.Collection<Swift.UInt8>)
	@inlinable public var startIndex: Swift.Int { get }
	@inlinable public var endIndex: Swift.Int { get }
	@inlinable public subscript(i: Swift.Int) -> Swift.UInt8 { get set }
	@inlinable public static func == (a: ArrayU8x4, b: ArrayU8x4) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public enum RustStr {}
extension Swift.String {
	@inlinable public func asRef() -> Ref<RustStr>
}
extension Ref where T == RustStr {
	@inlinable public func clone() throws(CheckError) -> Swift.String
}
public enum RustSliceU8 {}
extension Bytes {
	@inlinable public func asRef() -> Ref<RustSliceU8>
}
extension Ref where T == RustSliceU8 {
	@inlinable public func clone() throws(CheckError) -> Bytes
}
extension ByteFields {
	@inlinable public func asRef() -> Ref<ByteFields>
}
extension ByteFields {
	@inlinable public func asMut() -> RefMut<ByteFields>
}
extension Ref where T == ByteFields {
	@inlinable public func clone() throws(CheckError) -> ByteFields
}
extension Clash {
	@inlinable public func asRef() -> Ref<Clash>
}
extension Clash {
	@inlinable public func asMut() -> RefMut<Clash>
}
extension Ref where T == Clash {
	@inlinable public func clone() throws(CheckError) -> Clash
}
extension Event {
	@inlinable public func asRef() -> Ref<Event>
}
extension Event {
	@inlinable public func asMut() -> RefMut<Event>
}
extension Ref where T == Event {
	@inlinable public func clone() throws(CheckError) -> Event
}
extension Extent {
	@inlinable public func asRef() -> Ref<Extent>
}
extension Extent {
	@inlinable public func asMut() -> RefMut<Extent>
}
extension Ref where T == Extent {
	@inlinable public func clone() throws(CheckError) -> Extent
}
extension Hits {
	@inlinable public func asRef() -> Ref<Hits>
}
extension Hits {
	@inlinable public func asMut() -> RefMut<Hits>
}
extension Ref where T == Hits {
	@inlinable public func clone() throws(CheckError) -> Hits
}
extension Label {
	@inlinable public func asRef() -> Ref<Label>
}
extension Label {
	@inlinable public func asMut() -> RefMut<Label>
}
extension Ref where T == Label {
	@inlinable public func clone() throws(CheckError) -> Label
}
extension Lamp {
	@inlinable public func asRef() -> Ref<Lamp>
}
extension Lamp {
	@inlinable public func asMut() -> RefMut<Lamp>
}
extension Ref where T == Lamp {
	@inlinable public func clone() throws(CheckError) -> Lamp
}
extension Packet {
	@inlinable public func asRef() -> Ref<Packet>
}
extension Packet {
	@inlinable public func asMut() -> RefMut<Packet>
}
extension Ref where T == Packet {
	@inlinable public func clone() throws(CheckError) -> Packet
}
extension Parcel {
	@inlinable public func intoRef() throws(CheckError) -> Ref<Parcel>
}
extension Parcel {
	@inlinable public func intoMut() throws(CheckError) -> RefMut<Parcel>
}
extension Peer {
	@inlinable public func asRef() -> Ref<Peer>
}
extension Peer {
	@inlinable public func asMut() -> RefMut<Peer>
}
extension Ref where T == Peer {
	@inlinable public func clone() throws(CheckError) -> Peer
}
extension Point {
	@inlinable public func asRef() -> Ref<Point>
}
extension Point {
	@inlinable public func asMut() -> RefMut<Point>
}
extension Ref where T == Point {
	@inlinable public func clone() throws(CheckError) -> Point
}
extension Reading {
	@inlinable public func asRef() -> Ref<Reading>
}
extension Reading {
	@inlinable public func asMut() -> RefMut<Reading>
}
extension Ref where T == Reading {
	@inlinable public func clone() throws(CheckError) -> Reading
}
extension Regs {
	@inlinable public func asRef() -> Ref<Regs>
}
extension Regs {
	@inlinable public func asMut() -> RefMut<Regs>
}
extension Ref where T == Regs {
	@inlinable public func clone() throws(CheckError) -> Regs
}
extension Score {
	@inlinable public func asRef() -> Ref<Score>
}
extension Score {
	@inlinable public func asMut() -> RefMut<Score>
}
extension Ref where T == Score {
	@inlinable public func clone() throws(CheckError) -> Score
}
extension Seat {
	@inlinable public func intoRef() throws(CheckError) -> Ref<Seat>
}
extension Seat {
	@inlinable public func intoMut() throws(CheckError) -> RefMut<Seat>
}
extension Ref where T == Seat {
	@inlinable public func clone() throws(CheckError) -> Seat
}
extension Span {
	@inlinable public func asRef() -> Ref<Span>
}
extension Span {
	@inlinable public func asMut() -> RefMut<Span>
}
extension Ref where T == Span {
	@inlinable public func clone() throws(CheckError) -> Span
}
extension Stamped {
	@inlinable public func asRef() -> Ref<Stamped>
}
extension Stamped {
	@inlinable public func asMut() -> RefMut<Stamped>
}
extension Walk {
	@inlinable public func asRef() -> Ref<Walk>
}
extension Walk {
	@inlinable public func asMut() -> RefMut<Walk>
}
extension Ref where T == Walk {
	@inlinable public func clone() throws(CheckError) -> Walk
}
extension Weighted {
	@inlinable public func asRef() -> Ref<Weighted>
}
extension Weighted {
	@inlinable public func asMut() -> RefMut<Weighted>
}
extension Window {
	@inlinable public func asRef() -> Ref<Window>
}
extension Window {
	@inlinable public func asMut() -> RefMut<Window>
}
extension Ref where T == Window {
	@inlinable public func clone() throws(CheckError) -> Window
}
extension Word {
	@inlinable public func asRef() -> Ref<Word>
}
extension Word {
	@inlinable public func asMut() -> RefMut<Word>
}
extension Ref where T == Word {
	@inlinable public func clone() throws(CheckError) -> Word
}
extension ArrayU8x3 {
	@inlinable public func asRef() -> Ref<ArrayU8x3>
}
extension ArrayU8x3 {
	@inlinable public func asMut() -> RefMut<ArrayU8x3>
}
extension Ref where T == ArrayU8x3 {
	@inlinable public func clone() throws(CheckError) -> ArrayU8x3
}
public enum RustValue_api_bytes {}
@inlinable public func asRef_bytes(_ value: Bytes) -> Ref<RustValue_api_bytes>
extension Ref where T == RustValue_api_bytes {
	@inlinable public func clone() throws(CheckError) -> Bytes
}
public enum RustValue_api_hash_set_PathEntry {}
@inlinable public func asRef_hash_set_PathEntry(_ value: [PathEntry]) -> Ref<RustValue_api_hash_set_PathEntry>
public enum RustValue_api_option_Reading {}
@inlinable public func asRef_option_Reading(_ value: Reading?) -> Ref<RustValue_api_option_Reading>
@inlinable public func asMut_option_Reading(_ value: Reading?) -> RefMut<RustValue_api_option_Reading>
extension Ref where T == RustValue_api_option_Reading {
	@inlinable public func clone() throws(CheckError) -> Reading?
}
public enum RustValue_api_set_Rung {}
@inlinable public func asRef_set_Rung(_ value: [Rung]) throws(CheckError) -> Ref<RustValue_api_set_Rung>
extension Ref where T == RustValue_api_set_Rung {
	@inlinable public func clone() throws(CheckError) -> [Rung]
}
public enum RustValue_api_slice_ByteFields {}
@inlinable public func asRef_slice_ByteFields(_ value: [ByteFields]) -> Ref<RustValue_api_slice_ByteFields>
extension Ref where T == RustValue_api_slice_ByteFields {
	@inlinable public func clone() throws(CheckError) -> [ByteFields]
}
public enum RustValue_api_slice_Fudged {}
@inlinable public func intoRef_slice_Fudged(_ value: consuming UniqueArray<Fudged>) throws(CheckError) -> Ref<RustValue_api_slice_Fudged>
extension Ref where T == RustValue_api_slice_Fudged {
	@inlinable public func clone() throws(CheckError) -> UniqueArray<Fudged>
}
public enum RustValue_api_slice_Label {}
@inlinable public func asRef_slice_Label(_ value: [Label]) -> Ref<RustValue_api_slice_Label>
extension Ref where T == RustValue_api_slice_Label {
	@inlinable public func clone() throws(CheckError) -> [Label]
}
public enum RustValue_api_slice_Point {}
@inlinable public func asRef_slice_Point(_ value: [Point]) -> Ref<RustValue_api_slice_Point>
extension Ref where T == RustValue_api_slice_Point {
	@inlinable public func clone() throws(CheckError) -> [Point]
}
public enum RustValue_api_slice_Ticket {}
@inlinable public func asRef_slice_Ticket(_ value: [Ticket]) -> Ref<RustValue_api_slice_Ticket>
extension Ref where T == RustValue_api_slice_Ticket {
	@inlinable public func clone() throws(CheckError) -> [Ticket]
}
public enum RustValue_api_slice_bytes {}
@inlinable public func asRef_slice_bytes(_ value: [Bytes]) -> Ref<RustValue_api_slice_bytes>
extension Ref where T == RustValue_api_slice_bytes {
	@inlinable public func clone() throws(CheckError) -> [Bytes]
}
public enum RustValue_api_slice_i64 {}
@inlinable public func asRef_slice_i64(_ value: [Swift.Int64]) -> Ref<RustValue_api_slice_i64>
extension Ref where T == RustValue_api_slice_i64 {
	@inlinable public func clone() throws(CheckError) -> [Swift.Int64]
}
public enum RustValue_api_slice_string {}
@inlinable public func asRef_slice_string(_ value: [Swift.String]) -> Ref<RustValue_api_slice_string>
extension Ref where T == RustValue_api_slice_string {
	@inlinable public func clone() throws(CheckError) -> [Swift.String]
}
public enum RustValue_api_slice_u32 {}
@inlinable public func asRef_slice_u32(_ value: [Swift.UInt32]) -> Ref<RustValue_api_slice_u32>
extension Ref where T == RustValue_api_slice_u32 {
	@inlinable public func clone() throws(CheckError) -> [Swift.UInt32]
}
public enum RustValue_api_string {}
@inlinable public func asRef_string(_ value: Swift.String) -> Ref<RustValue_api_string>
extension Ref where T == RustValue_api_string {
	@inlinable public func clone() throws(CheckError) -> Swift.String
}
public enum RustValue_api_tuple_vec_u8 {}
@inlinable public func asRef_tuple_vec_u8(_ value: Bytes) -> Ref<RustValue_api_tuple_vec_u8>
@inlinable public func asMut_tuple_vec_u8(_ value: Bytes) -> RefMut<RustValue_api_tuple_vec_u8>
extension Ref where T == RustValue_api_tuple_vec_u8 {
	@inlinable public func clone() throws(CheckError) -> Bytes
}
public enum RustValue_api_tuple_vec_u8_u32 {}
@inlinable public func asRef_tuple_vec_u8_u32(_ value: (Bytes, Swift.UInt32)) -> Ref<RustValue_api_tuple_vec_u8_u32>
@inlinable public func asMut_tuple_vec_u8_u32(_ value: (Bytes, Swift.UInt32)) -> RefMut<RustValue_api_tuple_vec_u8_u32>
extension Ref where T == RustValue_api_tuple_vec_u8_u32 {
	@inlinable public func clone() throws(CheckError) -> (Bytes, Swift.UInt32)
}
extension Swift.UInt32 {
	@inlinable public func asRef() -> Ref<Swift.UInt32>
}
extension Swift.UInt32 {
	@inlinable public func asMut() -> RefMut<Swift.UInt32>
}
extension Ref where T == Swift.UInt32 {
	@inlinable public func clone() throws(CheckError) -> Swift.UInt32
}
public enum RustValue_api_vec_Point {}
@inlinable public func asRef_vec_Point(_ value: [Point]) -> Ref<RustValue_api_vec_Point>
extension Ref where T == RustValue_api_vec_Point {
	@inlinable public func clone() throws(CheckError) -> [Point]
}
public enum RustValue_api_vec_u8 {}
@inlinable public func asRef_vec_u8(_ value: Bytes) -> Ref<RustValue_api_vec_u8>
extension Ref where T == RustValue_api_vec_u8 {
	@inlinable public func clone() throws(CheckError) -> Bytes
}
public protocol View_api_ByteFields_arg: ~Copyable, ~Escapable {
	func _api_ByteFields_arg<R: ~Copyable>(_ body: (api_ByteFields_arg) throws -> R) throws -> R
}
extension ByteFields: View_api_ByteFields_arg {
	@inlinable public func _api_ByteFields_arg<R: ~Copyable>(_ body: (api_ByteFields_arg) throws -> R) throws -> R
}
extension Ref: View_api_ByteFields_arg where T == ByteFields {
	@inlinable public func _api_ByteFields_arg<R: ~Copyable>(_ body: (api_ByteFields_arg) throws -> R) throws -> R
}
extension RefMut: View_api_ByteFields_arg where T == ByteFields {
	@inlinable public func _api_ByteFields_arg<R: ~Copyable>(_ body: (api_ByteFields_arg) throws -> R) throws -> R
}
extension View_api_ByteFields_arg where Self: ~Copyable & ~Escapable {}
public protocol View_api_Label_arg: ~Copyable, ~Escapable {
	func _api_Label_arg<R: ~Copyable>(_ body: (api_Label_arg) throws -> R) throws -> R
}
extension Label: View_api_Label_arg {
	@inlinable public func _api_Label_arg<R: ~Copyable>(_ body: (api_Label_arg) throws -> R) throws -> R
}
extension Ref: View_api_Label_arg where T == Label {
	@inlinable public func _api_Label_arg<R: ~Copyable>(_ body: (api_Label_arg) throws -> R) throws -> R
}
extension RefMut: View_api_Label_arg where T == Label {
	@inlinable public func _api_Label_arg<R: ~Copyable>(_ body: (api_Label_arg) throws -> R) throws -> R
}
extension View_api_Label_arg where Self: ~Copyable & ~Escapable {}
public protocol View_api_Span_arg: ~Copyable, ~Escapable {
	func _api_Span_arg<R: ~Copyable>(_ body: (api_Span_arg) throws -> R) throws -> R
}
extension Span: View_api_Span_arg {
	@inlinable public func _api_Span_arg<R: ~Copyable>(_ body: (api_Span_arg) throws -> R) throws -> R
}
extension Ref: View_api_Span_arg where T == Span {
	@inlinable public func _api_Span_arg<R: ~Copyable>(_ body: (api_Span_arg) throws -> R) throws -> R
}
extension RefMut: View_api_Span_arg where T == Span {
	@inlinable public func _api_Span_arg<R: ~Copyable>(_ body: (api_Span_arg) throws -> R) throws -> R
}
extension View_api_Span_arg where Self: ~Copyable & ~Escapable {}
public protocol View_api_bytes_arg: ~Copyable, ~Escapable {
	func _api_bytes_arg<R: ~Copyable>(_ body: (api_bytes_arg) throws -> R) throws -> R
}
extension Swift.Span: View_api_bytes_arg where Element == Swift.UInt8 {
	@inlinable public func _api_bytes_arg<R: ~Copyable>(_ body: (api_bytes_arg) throws -> R) throws -> R
}
extension Ref: View_api_bytes_arg where T == RustSliceU8 {
	@inlinable public func _api_bytes_arg<R: ~Copyable>(_ body: (api_bytes_arg) throws -> R) throws -> R
}
extension RefMut: View_api_bytes_arg where T == RustSliceU8 {
	@inlinable public func _api_bytes_arg<R: ~Copyable>(_ body: (api_bytes_arg) throws -> R) throws -> R
}
extension View_api_bytes_arg where Self: ~Copyable & ~Escapable {}
public protocol View_api_slice_ByteFields_arg: ~Copyable, ~Escapable {
	func _api_slice_ByteFields_arg<R: ~Copyable>(_ body: (api_slice_ByteFields_arg) throws -> R) throws -> R
}
extension Swift.Array: View_api_slice_ByteFields_arg where Element == ByteFields {
	@inlinable public func _api_slice_ByteFields_arg<R: ~Copyable>(_ body: (api_slice_ByteFields_arg) throws -> R) throws -> R
}
extension Ref: View_api_slice_ByteFields_arg where T == RustValue_api_slice_ByteFields {
	@inlinable public func _api_slice_ByteFields_arg<R: ~Copyable>(_ body: (api_slice_ByteFields_arg) throws -> R) throws -> R
}
extension RefMut: View_api_slice_ByteFields_arg where T == RustValue_api_slice_ByteFields {
	@inlinable public func _api_slice_ByteFields_arg<R: ~Copyable>(_ body: (api_slice_ByteFields_arg) throws -> R) throws -> R
}
extension View_api_slice_ByteFields_arg where Self: ~Copyable & ~Escapable {}
public protocol View_api_slice_Point_arg: ~Copyable, ~Escapable {
	func _api_slice_Point_arg<R: ~Copyable>(_ body: (api_slice_Point_arg) throws -> R) throws -> R
}
extension Swift.Array: View_api_slice_Point_arg where Element == Point {
	@inlinable public func _api_slice_Point_arg<R: ~Copyable>(_ body: (api_slice_Point_arg) throws -> R) throws -> R
}
extension Ref: View_api_slice_Point_arg where T == RustValue_api_slice_Point {
	@inlinable public func _api_slice_Point_arg<R: ~Copyable>(_ body: (api_slice_Point_arg) throws -> R) throws -> R
}
extension RefMut: View_api_slice_Point_arg where T == RustValue_api_slice_Point {
	@inlinable public func _api_slice_Point_arg<R: ~Copyable>(_ body: (api_slice_Point_arg) throws -> R) throws -> R
}
extension View_api_slice_Point_arg where Self: ~Copyable & ~Escapable {}
public protocol View_api_slice_bytes_arg: ~Copyable, ~Escapable {
	func _api_slice_bytes_arg<R: ~Copyable>(_ body: (api_slice_bytes_arg) throws -> R) throws -> R
}
extension Swift.Array: View_api_slice_bytes_arg where Element == Bytes {
	@inlinable public func _api_slice_bytes_arg<R: ~Copyable>(_ body: (api_slice_bytes_arg) throws -> R) throws -> R
}
extension Ref: View_api_slice_bytes_arg where T == RustValue_api_slice_bytes {
	@inlinable public func _api_slice_bytes_arg<R: ~Copyable>(_ body: (api_slice_bytes_arg) throws -> R) throws -> R
}
extension RefMut: View_api_slice_bytes_arg where T == RustValue_api_slice_bytes {
	@inlinable public func _api_slice_bytes_arg<R: ~Copyable>(_ body: (api_slice_bytes_arg) throws -> R) throws -> R
}
extension View_api_slice_bytes_arg where Self: ~Copyable & ~Escapable {}
public protocol View_api_slice_i64_arg: ~Copyable, ~Escapable {
	func _api_slice_i64_arg<R: ~Copyable>(_ body: (api_slice_i64_arg) throws -> R) throws -> R
}
extension Swift.Span: View_api_slice_i64_arg where Element == Swift.Int64 {
	@inlinable public func _api_slice_i64_arg<R: ~Copyable>(_ body: (api_slice_i64_arg) throws -> R) throws -> R
}
extension Ref: View_api_slice_i64_arg where T == RustValue_api_slice_i64 {
	@inlinable public func _api_slice_i64_arg<R: ~Copyable>(_ body: (api_slice_i64_arg) throws -> R) throws -> R
}
extension RefMut: View_api_slice_i64_arg where T == RustValue_api_slice_i64 {
	@inlinable public func _api_slice_i64_arg<R: ~Copyable>(_ body: (api_slice_i64_arg) throws -> R) throws -> R
}
extension View_api_slice_i64_arg where Self: ~Copyable & ~Escapable {}
public protocol View_api_slice_string_arg: ~Copyable, ~Escapable {
	func _api_slice_string_arg<R: ~Copyable>(_ body: (api_slice_string_arg) throws -> R) throws -> R
}
extension Swift.Array: View_api_slice_string_arg where Element == Swift.String {
	@inlinable public func _api_slice_string_arg<R: ~Copyable>(_ body: (api_slice_string_arg) throws -> R) throws -> R
}
extension Ref: View_api_slice_string_arg where T == RustValue_api_slice_string {
	@inlinable public func _api_slice_string_arg<R: ~Copyable>(_ body: (api_slice_string_arg) throws -> R) throws -> R
}
extension RefMut: View_api_slice_string_arg where T == RustValue_api_slice_string {
	@inlinable public func _api_slice_string_arg<R: ~Copyable>(_ body: (api_slice_string_arg) throws -> R) throws -> R
}
extension View_api_slice_string_arg where Self: ~Copyable & ~Escapable {}
public protocol View_api_slice_u32_arg: ~Copyable, ~Escapable {
	func _api_slice_u32_arg<R: ~Copyable>(_ body: (api_slice_u32_arg) throws -> R) throws -> R
}
extension Swift.Span: View_api_slice_u32_arg where Element == Swift.UInt32 {
	@inlinable public func _api_slice_u32_arg<R: ~Copyable>(_ body: (api_slice_u32_arg) throws -> R) throws -> R
}
extension Ref: View_api_slice_u32_arg where T == RustValue_api_slice_u32 {
	@inlinable public func _api_slice_u32_arg<R: ~Copyable>(_ body: (api_slice_u32_arg) throws -> R) throws -> R
}
extension RefMut: View_api_slice_u32_arg where T == RustValue_api_slice_u32 {
	@inlinable public func _api_slice_u32_arg<R: ~Copyable>(_ body: (api_slice_u32_arg) throws -> R) throws -> R
}
extension View_api_slice_u32_arg where Self: ~Copyable & ~Escapable {}
public protocol View_api_str_arg: ~Copyable, ~Escapable {
	func _api_str_arg<R: ~Copyable>(_ body: (api_str_arg) throws -> R) throws -> R
}
extension Swift.String: View_api_str_arg {
	@inlinable public func _api_str_arg<R: ~Copyable>(_ body: (api_str_arg) throws -> R) throws -> R
}
extension Ref: View_api_str_arg where T == RustStr {
	@inlinable public func _api_str_arg<R: ~Copyable>(_ body: (api_str_arg) throws -> R) throws -> R
}
extension RefMut: View_api_str_arg where T == RustStr {
	@inlinable public func _api_str_arg<R: ~Copyable>(_ body: (api_str_arg) throws -> R) throws -> R
}
extension View_api_str_arg where Self: ~Copyable & ~Escapable {}
public struct Parcel: Sendable {
	public var mark: Mark
	public var payload: Bytes
	@inlinable public init(mark: Mark, payload: Bytes)
}
public struct NeedleF32: Sendable {
	public var level: Swift.Float
	@inlinable public init(level: Swift.Float)
}
public struct Weighted: Sendable {
	public var score: Score
	public var weight: Swift.UInt32
	@inlinable public init(score: Score, weight: Swift.UInt32)
	@inlinable public func total() throws(CheckError) -> Swift.UInt64
}
public struct Stamped: Sendable {
	public var at: Stamp
	public var count: Swift.UInt32
	@inlinable public init(at: Stamp, count: Swift.UInt32)
	@inlinable public func total() throws(CheckError) -> Swift.UInt64
}
public struct CancellationError_: Sendable {
	public var code: Swift.UInt32
	@inlinable public init(code: Swift.UInt32)
}
public struct PacketBatch: Sendable {
	public var packet: Packet
	public var parts: [Swift.String]
	public var tail: FixedArray3<Swift.UInt16>
	@inlinable public init(packet: Packet, parts: [Swift.String], tail: FixedArray3<Swift.UInt16>)
}
public struct Hasher: Sendable {
	public var seed: Swift.UInt8
	@inlinable public init(seed: Swift.UInt8)
}
public struct IdKey: Sendable, Hashable {
	public var id: Swift.UInt32
	public var ignored: Swift.Double
	public var kotlin: PathBuf
	public var handle: CopyKey?
	@inlinable public init(id: Swift.UInt32, ignored: Swift.Double, kotlin: PathBuf, handle: CopyKey?)
	@inlinable public static func == (a: IdKey, b: IdKey) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public struct Size: Sendable, CustomDebugStringConvertible, Equatable {
	public var width: Swift.UInt32
	public var height: Swift.UInt32
	@inlinable public init(width: Swift.UInt32, height: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Size, b: Size) -> Swift.Bool
}
public struct Point: Sendable, CustomDebugStringConvertible, Equatable {
	public var x: Swift.Int32
	public var y: Swift.Int32
	@inlinable public init(x: Swift.Int32, y: Swift.Int32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Point, b: Point) -> Swift.Bool
	@inlinable public static func `default`() -> Point
	@inlinable public func offset(_ dx: Swift.Int32, _ dy: Swift.Int32) -> Point
	@inlinable public static func getX() -> Swift.Int32
}
public struct Label: Sendable, CustomDebugStringConvertible, Equatable {
	public var name: Swift.String
	public var at: Point?
	public var ttl: RustDuration?
	@inlinable public init(name: Swift.String, at: Point?, ttl: RustDuration?)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Label, b: Label) -> Swift.Bool
}
public struct Note: Sendable, CustomDebugStringConvertible, Equatable {
	public var text: Swift.String?
	@inlinable public init(text: Swift.String?)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Note, b: Note) -> Swift.Bool
	@inlinable public static func `default`() -> Note
}
public struct Reading: Sendable, CustomDebugStringConvertible, Equatable {
	public var ok: Swift.Bool
	public var level: Swift.Float
	public var ratio: Swift.Double
	public var mark: Swift.Unicode.Scalar
	public var shape: Shape
	public var at: Point
	public var note: Swift.String
	public var count: Swift.UInt64
	public var offset: Swift.Int8
	public var len: Swift.UInt
	public var tag: Swift.UInt16
	@inlinable public init(ok: Swift.Bool, level: Swift.Float, ratio: Swift.Double, mark: Swift.Unicode.Scalar, shape: Shape, at: Point, note: Swift.String, count: Swift.UInt64, offset: Swift.Int8, len: Swift.UInt, tag: Swift.UInt16)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Reading, b: Reading) -> Swift.Bool
	@inlinable public func next() throws(CheckError) -> Reading?
}
public struct Packaged: Sendable, CustomDebugStringConvertible, Equatable {
	public var api: Swift.UInt32
	@inlinable public init(api: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Packaged, b: Packaged) -> Swift.Bool
	@inlinable public func point() -> Point
	@inlinable public func shape() -> Shape
}
public struct Atlas: Sendable, CustomDebugStringConvertible, Equatable {
	public var points: [(Swift.String, Point)]
	public var ids: [Swift.UInt32]
	@inlinable public init(points: [(Swift.String, Point)], ids: [Swift.UInt32])
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Atlas, b: Atlas) -> Swift.Bool
	@inlinable public func with(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable, _ at: Point) throws(CheckError) -> Atlas
}
public struct Span: Sendable, CustomDebugStringConvertible, Equatable {
	public var bounds: (Swift.UInt32, Swift.UInt32)
	public var named: (Swift.String, Shape)?
	@inlinable public init(bounds: (Swift.UInt32, Swift.UInt32), named: (Swift.String, Shape)?)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Span, b: Span) -> Swift.Bool
}
public struct Window: Sendable, CustomDebugStringConvertible, Equatable {
	public var range: RangeU64
	public var end: BoundU64
	@inlinable public init(range: RangeU64, end: BoundU64)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Window, b: Window) -> Swift.Bool
	@inlinable public func contains(_ n: Swift.UInt64) throws(CheckError) -> Swift.Bool
}
public struct Ticket: Sendable, CustomDebugStringConvertible, Equatable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Ticket, b: Ticket) -> Swift.Bool
	@inlinable public static func new(_ number: Swift.UInt32) -> Ticket
	@inlinable public func number() -> Swift.UInt32
	@inlinable public func wait()
	@inlinable public static func clones() -> Swift.UInt32
}
public struct Seat: Sendable, CustomDebugStringConvertible, Equatable {
	public var mark: Mark
	public var row: Swift.UInt32
	@inlinable public init(mark: Mark, row: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Seat, b: Seat) -> Swift.Bool
	@inlinable public func count() throws(CheckError) -> Swift.UInt64
}
public struct Stamp: Sendable, CustomDebugStringConvertible, Equatable, Comparable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Stamp, b: Stamp) -> Swift.Bool
	@inlinable public static func < (a: Stamp, b: Stamp) -> Swift.Bool
	@inlinable public static func <= (a: Stamp, b: Stamp) -> Swift.Bool
	@inlinable public static func > (a: Stamp, b: Stamp) -> Swift.Bool
	@inlinable public static func >= (a: Stamp, b: Stamp) -> Swift.Bool
	@inlinable public static func `default`() -> Stamp
	@inlinable public static func fromMillis(_ millis: Swift.UInt64) -> Stamp
	@inlinable public func secs() -> Swift.UInt64
	@inlinable public func whole() -> Stamp
	@inlinable public func later(_ other: Stamp) -> Swift.Bool
}
public struct Moment: Sendable, CustomDebugStringConvertible, Equatable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Moment, b: Moment) -> Swift.Bool
	@inlinable public static func new(_ ticks: Swift.UInt64, _ rate: Swift.UInt64) -> Moment?
	@inlinable public func millis() -> Swift.UInt64
	@inlinable public func after(_ ticks: Swift.UInt64) -> Moment
}
public struct LongArray: Sendable, CustomDebugStringConvertible, Equatable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: LongArray, b: LongArray) -> Swift.Bool
	@inlinable public static func new(_ low: Swift.UInt64, _ high: Swift.UInt64) -> LongArray
	@inlinable public func c() -> Swift.UInt64
	@inlinable public func also(_ f: @Sendable (Swift.UInt64) -> Void)
}
public struct JvmField: Sendable, CustomDebugStringConvertible, Equatable {
	public var n: Swift.UInt32
	@inlinable public init(n: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: JvmField, b: JvmField) -> Swift.Bool
}
public struct JvmStatic: Sendable, CustomDebugStringConvertible, Equatable {
	public var n: Swift.UInt32
	@inlinable public init(n: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: JvmStatic, b: JvmStatic) -> Swift.Bool
}
public struct OptIn: Sendable, CustomDebugStringConvertible, Equatable {
	public var n: Swift.UInt32
	@inlinable public init(n: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: OptIn, b: OptIn) -> Swift.Bool
}
public struct Wide: Sendable, CustomDebugStringConvertible, Equatable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Wide, b: Wide) -> Swift.Bool
	@inlinable public static func new(_ seed: Swift.UInt64) -> Wide
	@inlinable public func sum() -> Swift.UInt64
}
public struct Clocked: Sendable, CustomDebugStringConvertible, Equatable {
	public var at: Moment
	public var count: Swift.UInt32
	@inlinable public init(at: Moment, count: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Clocked, b: Clocked) -> Swift.Bool
}
public struct Rated: Sendable, CustomDebugStringConvertible, Equatable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Rated, b: Rated) -> Swift.Bool
	@inlinable public static func new(_ count: Swift.UInt64, _ scale: Swift.UInt64) -> Rated
	@inlinable public func scale() -> Swift.UInt64
}
public struct Score: Sendable, CustomDebugStringConvertible {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func of(_ count: Swift.UInt64) -> Score
	@inlinable public func count() -> Swift.UInt64
	@inlinable public mutating func add(_ other: Score) throws(CheckError)
	@inlinable public func doubled() -> Score
	@inlinable public mutating func take() throws(CheckError) -> Swift.UInt64
	@inlinable public mutating func note(_ mark: Mark) throws(CheckError) -> Swift.UInt64
	@inlinable public mutating func absorb(_ other: inout RefMut<Score>) throws(CheckError) -> (Swift.UInt64, Swift.UInt64)
}
public struct Hits: Sendable, CustomDebugStringConvertible, Equatable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Hits, b: Hits) -> Swift.Bool
	@inlinable public static func `default`() -> Hits
	@inlinable public var hitsGet: Swift.UInt64 { get }
	@inlinable public mutating func hitsSet(_ value: Swift.UInt64) throws(CheckError)
	@inlinable public var missesGet: Swift.UInt64 { get }
	@inlinable public mutating func missesSet(_ value: Swift.UInt64) throws(CheckError)
	@inlinable public static func of(_ hits: Swift.UInt64, _ misses: Swift.UInt64) -> Hits
	@inlinable public mutating func add(_ other: Hits) throws(CheckError)
	@inlinable public mutating func eq(_ other: Hits) throws(CheckError) -> Swift.Bool
}
public struct Regs: Sendable, CustomDebugStringConvertible, Equatable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Regs, b: Regs) -> Swift.Bool
	@inlinable public var fcwGet: Swift.UInt16 { get }
	@inlinable public mutating func fcwSet(_ value: Swift.UInt16) throws(CheckError)
	@inlinable public var wideGet: Swift.UInt64 { get }
	@inlinable public mutating func wideSet(_ value: Swift.UInt64) throws(CheckError)
	@inlinable public var atGet: Point { get }
	@inlinable public mutating func atSet(_ value: Point) throws(CheckError)
	@inlinable public var tagGet: Swift.UInt8 { get }
	@inlinable public mutating func tagSet(_ value: Swift.UInt8) throws(CheckError)
	@inlinable public static func new(_ fcw: Swift.UInt16, _ wide: Swift.UInt64, _ at: Point) -> Regs
	@inlinable public func seed() -> Swift.UInt8
}
public struct Extent: Sendable, CustomDebugStringConvertible, Equatable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Extent, b: Extent) -> Swift.Bool
	@inlinable public var startGet: Swift.UInt64 { get }
	@inlinable public mutating func startSet(_ value: Swift.UInt64) throws(CheckError)
	@inlinable public static func new(_ start: Swift.UInt64, _ len: Swift.UInt64) -> Extent
	@inlinable public func end() -> Swift.UInt64
	@inlinable public mutating func slide(_ by: Swift.UInt64) throws(CheckError) -> Swift.UInt64
}
public struct Badged: Equatable {
	public var badge: Badge
	@inlinable public init(badge: Badge)
	@inlinable public static func == (a: Badged, b: Badged) -> Swift.Bool
	@inlinable public static func `default`() -> Badged
	@inlinable public func onOwnThread() throws(CheckError) -> Swift.Bool
}
public struct MaybeBadged {
	public var badge: Badge?
	@inlinable public init(badge: Badge?)
	@inlinable public static func `default`() -> MaybeBadged
}
public struct Loose: Sendable, CustomDebugStringConvertible, Equatable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Loose, b: Loose) -> Swift.Bool
	@inlinable public static func new(_ n: Swift.UInt32, _ tag: Swift.UInt32) -> Loose
	@inlinable public func tag() -> Swift.UInt32
}
public struct PlainFields: Sendable, CustomDebugStringConvertible, Equatable {
	public var n: Swift.UInt64
	public var on: Swift.Bool
	@inlinable public init(n: Swift.UInt64, on: Swift.Bool)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: PlainFields, b: PlainFields) -> Swift.Bool
}
public struct Packet: Sendable {
	public var seq: Swift.UInt32
	public var payload: Bytes
	@inlinable public init(seq: Swift.UInt32, payload: Bytes)
	@inlinable public mutating func advance() throws(CheckError)
}
public struct ByteFields: Sendable {
	public var payload: Bytes
	public var extra: Bytes?
	public var parts: [Bytes]
	public var item: ByteItem
	@inlinable public init(payload: Bytes, extra: Bytes?, parts: [Bytes], item: ByteItem)
}
public struct PairSizeU8: Sendable, CustomDebugStringConvertible, Equatable {
	public var left: Size
	public var right: Swift.UInt8
	@inlinable public init(left: Size, right: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: PairSizeU8, b: PairSizeU8) -> Swift.Bool
	@inlinable public func swap() -> PairU8Size
}
public struct PairNonZeroU16: Sendable, CustomDebugStringConvertible, Equatable {
	public var left: NonZero<Swift.UInt16>
	public var right: NonZero<Swift.UInt16>
	@inlinable public init(left: NonZero<Swift.UInt16>, right: NonZero<Swift.UInt16>)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: PairNonZeroU16, b: PairNonZeroU16) -> Swift.Bool
	@inlinable public func swap() -> PairNonZeroU16
	@inlinable public func even() -> Swift.Bool
}
public struct PairU32: Sendable, CustomDebugStringConvertible, Equatable {
	public var left: Swift.UInt32
	public var right: Swift.UInt32
	@inlinable public init(left: Swift.UInt32, right: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: PairU32, b: PairU32) -> Swift.Bool
	@inlinable public func swap() -> PairU32
	@inlinable public func even() -> Swift.Bool
	@inlinable public func sum() -> Swift.UInt32
	@inlinable public func besideSize(_ right: Size) -> PairU8Size
}
public struct PairU8Size: Sendable, CustomDebugStringConvertible, Equatable {
	public var left: Swift.UInt8
	public var right: Size
	@inlinable public init(left: Swift.UInt8, right: Size)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: PairU8Size, b: PairU8Size) -> Swift.Bool
	@inlinable public func swap() -> PairSizeU8
}
public struct LeftRightU8: Sendable, CustomDebugStringConvertible, Equatable {
	public var value: RightU8
	@inlinable public init(value: RightU8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: LeftRightU8, b: LeftRightU8) -> Swift.Bool
}
public struct LeftU8: Sendable, CustomDebugStringConvertible, Equatable {
	public var value: Swift.UInt8
	@inlinable public init(value: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: LeftU8, b: LeftU8) -> Swift.Bool
}
public struct RightLeftU8: Sendable, CustomDebugStringConvertible, Equatable {
	public var value: LeftU8
	@inlinable public init(value: LeftU8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: RightLeftU8, b: RightLeftU8) -> Swift.Bool
}
public struct RightU8: Sendable, CustomDebugStringConvertible, Equatable {
	public var value: Swift.UInt8
	@inlinable public init(value: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: RightU8, b: RightU8) -> Swift.Bool
}
public struct InnerU8: Sendable, CustomDebugStringConvertible, Equatable {
	public var value: Swift.UInt8
	@inlinable public init(value: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: InnerU8, b: InnerU8) -> Swift.Bool
}
public struct BoxedU16: Sendable, CustomDebugStringConvertible, Equatable {
	public var value: Swift.UInt16
	@inlinable public init(value: Swift.UInt16)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: BoxedU16, b: BoxedU16) -> Swift.Bool
}
public struct BoxedU8: Sendable, CustomDebugStringConvertible, Equatable {
	public var value: Swift.UInt8
	@inlinable public init(value: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: BoxedU8, b: BoxedU8) -> Swift.Bool
}
public struct LogCount: Sendable, CustomDebugStringConvertible, Equatable {
	public var kept: Swift.UInt32
	@inlinable public init(kept: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: LogCount, b: LogCount) -> Swift.Bool
}
public struct WrapU32: Sendable, CustomDebugStringConvertible, Equatable {
	public var value: Swift.UInt32
	@inlinable public init(value: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: WrapU32, b: WrapU32) -> Swift.Bool
}
public struct PolarTurn: Sendable, CustomDebugStringConvertible, Equatable {
	public var whole: Swift.UInt8
	@inlinable public init(whole: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: PolarTurn, b: PolarTurn) -> Swift.Bool
}
public struct Peer: Sendable, CustomDebugStringConvertible, Equatable {
	public var addr: SocketAddr
	public var names: [Swift.String]
	@inlinable public init(addr: SocketAddr, names: [Swift.String])
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Peer, b: Peer) -> Swift.Bool
	@inlinable public func aliases() throws(CheckError) -> [Swift.String]
	@inlinable public func next(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Peer
}
public struct Shadowed: Sendable, CustomDebugStringConvertible, Equatable {
	public var other: [Swift.Int32]
	public var a: Swift.UInt8
	public var b: Swift.UInt8
	@inlinable public init(other: [Swift.Int32], a: Swift.UInt8, b: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Shadowed, b: Shadowed) -> Swift.Bool
}
public struct Numbers: Sendable, CustomDebugStringConvertible, Equatable {
	public var u16s: [Swift.UInt16]
	public var u32s: [Swift.UInt32]
	public var u64s: [Swift.UInt64]
	public var i8s: [Swift.Int8]
	public var i16s: [Swift.Int16]
	public var i32s: [Swift.Int32]
	public var i64s: [Swift.Int64]
	public var f32s: [Swift.Float]
	public var f64s: [Swift.Double]
	public var some: [Swift.Int32]?
	@inlinable public init(u16s: [Swift.UInt16], u32s: [Swift.UInt32], u64s: [Swift.UInt64], i8s: [Swift.Int8], i16s: [Swift.Int16], i32s: [Swift.Int32], i64s: [Swift.Int64], f32s: [Swift.Float], f64s: [Swift.Double], some: [Swift.Int32]?)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Numbers, b: Numbers) -> Swift.Bool
	@inlinable public static func edges() -> Numbers
	@inlinable public static func zero(_ negative: Swift.Bool) -> Numbers
	@inlinable public func reversed() -> Numbers
}
public struct Measure: Sendable, CustomDebugStringConvertible, Equatable {
	public var value: Swift.Double
	public var numbers: Numbers
	@inlinable public init(value: Swift.Double, numbers: Numbers)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Measure, b: Measure) -> Swift.Bool
	@inlinable public static func new(_ value: Swift.Double, _ negative: Swift.Bool) -> Measure
}
public struct LimitsBytes: Sendable, CustomDebugStringConvertible, Equatable {
	public var low: Bytes
	public var high: Bytes
	@inlinable public init(low: Bytes, high: Bytes)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: LimitsBytes, b: LimitsBytes) -> Swift.Bool
}
public struct LimitsDuration: Sendable, CustomDebugStringConvertible, Equatable {
	public var low: RustDuration
	public var high: RustDuration
	@inlinable public init(low: RustDuration, high: RustDuration)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: LimitsDuration, b: LimitsDuration) -> Swift.Bool
}
public struct Page: Sendable, CustomDebugStringConvertible, Equatable {
	public var size: Swift.UInt32
	@inlinable public init(size: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Page, b: Page) -> Swift.Bool
	@inlinable public static func `default`() throws(CheckError) -> Page
}
public struct Booth: Sendable, CustomDebugStringConvertible, Equatable {
	public var mark: Mark
	@inlinable public init(mark: Mark)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Booth, b: Booth) -> Swift.Bool
}
public struct Cancelled: Sendable, CustomDebugStringConvertible, Equatable {
	public var step: Swift.UInt8
	@inlinable public init(step: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Cancelled, b: Cancelled) -> Swift.Bool
}
public struct StartSeekable: Sendable, CustomDebugStringConvertible, Equatable {
	public var at: Swift.UInt64
	@inlinable public init(at: Swift.UInt64)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: StartSeekable, b: StartSeekable) -> Swift.Bool
}
public struct DoubleArray: Sendable, CustomDebugStringConvertible, Equatable {
	public var len: Swift.UInt32
	@inlinable public init(len: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: DoubleArray, b: DoubleArray) -> Swift.Bool
}
public struct NonZeros: Sendable, CustomDebugStringConvertible {
	public var u8: NonZero<Swift.UInt8>
	public var u16: NonZero<Swift.UInt16>
	public var u32: NonZero<Swift.UInt32>
	public var u64: NonZero<Swift.UInt64>
	public var usize: NonZero<Swift.UInt>
	public var i8: NonZero<Swift.Int8>
	public var i16: NonZero<Swift.Int16>
	public var i32: NonZero<Swift.Int32>
	public var i64: NonZero<Swift.Int64>
	public var isize: NonZero<Swift.Int>
	@inlinable public init(u8: NonZero<Swift.UInt8>, u16: NonZero<Swift.UInt16>, u32: NonZero<Swift.UInt32>, u64: NonZero<Swift.UInt64>, usize: NonZero<Swift.UInt>, i8: NonZero<Swift.Int8>, i16: NonZero<Swift.Int16>, i32: NonZero<Swift.Int32>, i64: NonZero<Swift.Int64>, isize: NonZero<Swift.Int>)
	@inlinable public var debugDescription: Swift.String { get }
}
public struct A: Sendable, CustomDebugStringConvertible, Equatable {
	public var b: Swift.UInt8
	@inlinable public init(b: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: A, b: A) -> Swift.Bool
}
public struct Qualifiers: Sendable, Equatable {
	public var api: Swift.Double
	public var kotlin: Swift.Double
	@inlinable public init(api: Swift.Double, kotlin: Swift.Double)
	@inlinable public static func == (a: Qualifiers, b: Qualifiers) -> Swift.Bool
}
public struct Version: Sendable, CustomDebugStringConvertible, Equatable, Comparable {
	public var major: Swift.UInt16
	public var minor: Swift.UInt16
	@inlinable public init(major: Swift.UInt16, minor: Swift.UInt16)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Version, b: Version) -> Swift.Bool
	@inlinable public static func < (a: Version, b: Version) -> Swift.Bool
	@inlinable public static func <= (a: Version, b: Version) -> Swift.Bool
	@inlinable public static func > (a: Version, b: Version) -> Swift.Bool
	@inlinable public static func >= (a: Version, b: Version) -> Swift.Bool
}
public struct Spot: Sendable, CustomDebugStringConvertible, Equatable {
	public var x: Swift.UInt32
	public var y: Swift.UInt32
	@inlinable public init(x: Swift.UInt32, y: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Spot, b: Spot) -> Swift.Bool
	@inlinable public static func deserialize(_ deserializer: consuming Json) throws(CallError<StringError>) -> Spot
}
public struct Deprecated: Sendable, CustomDebugStringConvertible, Equatable {
	public var on: Swift.Bool
	@available(*, deprecated) @inlinable public var lower: Swift.UInt32 { get set }
	public var deprecated: Swift.Bool
	@inlinable public init(on: Swift.Bool, lower: Swift.UInt32, deprecated: Swift.Bool)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Deprecated, b: Deprecated) -> Swift.Bool
	@inlinable public static func `default`() -> Deprecated
}
public struct Dial: Sendable, CustomDebugStringConvertible, Equatable {
	public var level: Swift.UInt64
	@available(*, deprecated, message: "keep the `Dial` from before the turn") @inlinable public var before: Swift.UInt64 { get set }
	@inlinable public init(level: Swift.UInt64, before: Swift.UInt64)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Dial, b: Dial) -> Swift.Bool
	@inlinable public static func `default`() -> Dial
	@inlinable public func turn(_ by: Swift.UInt64) throws(Error) -> Dial
	@available(*, deprecated, message: "turn it by `LIMIT` with `Dial::turn`") @inlinable public func max() -> Dial
}
@available(*, deprecated, message: "use `Dial`, whose 'level' is \"the same\" at $0\nand past it") public struct Knob: Sendable, CustomDebugStringConvertible, Equatable {
	public var level: Swift.UInt64
	@inlinable public init(level: Swift.UInt64)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Knob, b: Knob) -> Swift.Bool
	@inlinable public static func `default`() -> Knob
	@inlinable public func doubled() -> Swift.UInt64
}
public struct Walk: Sendable, CustomDebugStringConvertible, Equatable {
	public var taken: Swift.UInt32
	public var last: Swift.String
	@inlinable public init(taken: Swift.UInt32, last: Swift.String)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Walk, b: Walk) -> Swift.Bool
	@inlinable public static func `default`() -> Walk
	@inlinable public mutating func step(_ n: Swift.UInt32, _ last: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.UInt32
}
public struct Cell: Sendable, CustomDebugStringConvertible, Hashable {
	public var row: Swift.UInt32
	public var col: Swift.UInt32
	@inlinable public init(row: Swift.UInt32, col: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Cell, b: Cell) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public struct Grid: Sendable, CustomDebugStringConvertible, Equatable {
	public var named: [(Swift.String, Swift.UInt32)]
	public var cells: [(Cell, Swift.UInt32)]
	public var marked: [Cell]
	public var links: [Swift.UInt32: [(Swift.UInt32, Swift.UInt32)]]
	public var layers: [[(Cell, Swift.UInt32)]]
	public var weights: [(Cell, Swift.Double)]
	public var spare: [Cell]?
	public var layered: Option<[Cell]>?
	public var outcome: RustResult<[Cell], Swift.String>
	public var pair: (Swift.UInt32, [Cell])
	public var path: [Cell]
	public var marks: Marks
	@inlinable public init(named: [(Swift.String, Swift.UInt32)], cells: [(Cell, Swift.UInt32)], marked: [Cell], links: [Swift.UInt32: [(Swift.UInt32, Swift.UInt32)]], layers: [[(Cell, Swift.UInt32)]], weights: [(Cell, Swift.Double)], spare: [Cell]?, layered: Option<[Cell]>?, outcome: RustResult<[Cell], Swift.String>, pair: (Swift.UInt32, [Cell]), path: [Cell], marks: Marks)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Grid, b: Grid) -> Swift.Bool
}
public struct Tagged: Sendable, CustomDebugStringConvertible, Hashable, Comparable {
	public var id: Swift.UInt32
	public var label: Swift.String
	@inlinable public init(id: Swift.UInt32, label: Swift.String)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Tagged, b: Tagged) -> Swift.Bool
	@inlinable public static func < (a: Tagged, b: Tagged) -> Swift.Bool
	@inlinable public static func <= (a: Tagged, b: Tagged) -> Swift.Bool
	@inlinable public static func > (a: Tagged, b: Tagged) -> Swift.Bool
	@inlinable public static func >= (a: Tagged, b: Tagged) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public struct TaggedOuter: Sendable, Hashable {
	public var tag: Tagged
	public var count: Swift.UInt32
	@inlinable public init(tag: Tagged, count: Swift.UInt32)
	@inlinable public static func == (a: TaggedOuter, b: TaggedOuter) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public struct PathEntry: Sendable, Hashable {
	public var path: PathBuf
	public var count: Swift.UInt32
	@inlinable public init(path: PathBuf, count: Swift.UInt32)
	@inlinable public static func == (a: PathEntry, b: PathEntry) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public struct KeyFields: Sendable, Hashable {
	public var paths: [PathBuf]
	public var names: [(PathBuf, Swift.UInt32)]
	public var point: FixedArray2<Swift.UInt32>
	public var tags: [Tagged]
	public var address: SocketAddr
	public var bytes: Bytes
	public var elapsed: RustDuration
	@inlinable public init(paths: [PathBuf], names: [(PathBuf, Swift.UInt32)], point: FixedArray2<Swift.UInt32>, tags: [Tagged], address: SocketAddr, bytes: Bytes, elapsed: RustDuration)
	@inlinable public static func == (a: KeyFields, b: KeyFields) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public struct KeyRef_: Sendable, Hashable {
	public var key: CopyKey
	@inlinable public init(key: CopyKey)
	@inlinable public static func == (a: KeyRef_, b: KeyRef_) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public struct Word: Sendable {
	@inlinable public static func fixed() -> Word
}
public struct PolarPoint: Sendable, CustomDebugStringConvertible, Equatable {
	public var turns: Swift.UInt8
	public var distance: Swift.UInt32
	@inlinable public init(turns: Swift.UInt8, distance: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: PolarPoint, b: PolarPoint) -> Swift.Bool
}
public struct Polar_Turn: Sendable, CustomDebugStringConvertible, Equatable {
	public var part: Swift.UInt8
	@inlinable public init(part: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Polar_Turn, b: Polar_Turn) -> Swift.Bool
}
public struct MacrosStreams: Sendable, CustomDebugStringConvertible, Equatable {
	public var stdin: Swift.UInt8
	public var stdout: Swift.UInt8
	public var stderr: Swift.UInt8
	public var errno: Swift.UInt8
	@inlinable public init(stdin: Swift.UInt8, stdout: Swift.UInt8, stderr: Swift.UInt8, errno: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: MacrosStreams, b: MacrosStreams) -> Swift.Bool
}
public struct ClashTone: Sendable, CustomDebugStringConvertible, Equatable {
	public var hz: Swift.UInt16
	@inlinable public init(hz: Swift.UInt16)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashTone, b: ClashTone) -> Swift.Bool
}
public struct ClashTone_: Sendable, CustomDebugStringConvertible, Equatable {
	public var db: Swift.UInt8
	@inlinable public init(db: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashTone_, b: ClashTone_) -> Swift.Bool
}
public struct ClashSpan: Sendable, CustomStringConvertible, CustomDebugStringConvertible, Equatable {
	public var width: Swift.UInt32
	@inlinable public init(width: Swift.UInt32)
	@inlinable public var description: Swift.String { get }
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashSpan, b: ClashSpan) -> Swift.Bool
	@inlinable public func width_() -> Swift.UInt32
	@inlinable public func toString() -> Swift.String
}
public struct ClashAny: Sendable, CustomDebugStringConvertible, Hashable {
	public var typeUrl: Swift.String
	@inlinable public init(typeUrl: Swift.String)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashAny, b: ClashAny) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public struct ClashBreak: Sendable, CustomDebugStringConvertible, Equatable {
	public var _0: Swift.UInt8
	@inlinable public init(_ _0: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashBreak, b: ClashBreak) -> Swift.Bool
	@inlinable public static var SP_: ClashBreak { get }
	@inlinable public static var SP: ClashBreak { get }
}
public struct ClashMalformed: Sendable, CustomStringConvertible, CustomDebugStringConvertible, Equatable {
	public var at: Swift.UInt8
	@inlinable public init(at: Swift.UInt8)
	@inlinable public var description: Swift.String { get }
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashMalformed, b: ClashMalformed) -> Swift.Bool
	@inlinable public func `is`(_ at: Swift.UInt8) -> Swift.Bool
}
public struct ClashDescribed: Sendable, CustomStringConvertible, CustomDebugStringConvertible, Equatable {
	public var description_: Swift.UInt8
	public var debugDescription_: Swift.UInt8
	@inlinable public init(description_: Swift.UInt8, debugDescription_: Swift.UInt8)
	@inlinable public var description: Swift.String { get }
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashDescribed, b: ClashDescribed) -> Swift.Bool
}
public struct ClashErrno: Sendable, CustomDebugStringConvertible, Equatable {
	public var errno: Swift.Int32
	@inlinable public init(errno: Swift.Int32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashErrno, b: ClashErrno) -> Swift.Bool
	@inlinable public static var NULL: ClashErrno { get }
}
public struct ClashEscaped: Sendable, CustomDebugStringConvertible, Equatable {
	public var new: Swift.UInt8
	@inlinable public init(new: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashEscaped, b: ClashEscaped) -> Swift.Bool
	@inlinable public func delete(_ new: Swift.UInt8, _ new2: Swift.UInt8) -> Swift.UInt8
	@inlinable public func delete() -> Swift.UInt8
}
public struct ClashUnderscored: Sendable, CustomDebugStringConvertible, Equatable {
	public var new_: Swift.UInt8
	public var new: Swift.UInt8
	public var debug: Swift.UInt8
	public var `default`: Swift.UInt8
	@inlinable public init(new_: Swift.UInt8, new: Swift.UInt8, debug: Swift.UInt8, `default`: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashUnderscored, b: ClashUnderscored) -> Swift.Bool
	@inlinable public static func `default`() -> ClashUnderscored
}
public struct TlsPolicyLifetime: Sendable, CustomDebugStringConvertible, Equatable {
	public var seconds: Swift.UInt32
	@inlinable public init(seconds: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: TlsPolicyLifetime, b: TlsPolicyLifetime) -> Swift.Bool
}
public struct IoErrorKind: Sendable, CustomStringConvertible, CustomDebugStringConvertible, Hashable, Comparable {
	@inlinable public var description: Swift.String { get }
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: IoErrorKind, b: IoErrorKind) -> Swift.Bool
	@inlinable public static func < (a: IoErrorKind, b: IoErrorKind) -> Swift.Bool
	@inlinable public static func <= (a: IoErrorKind, b: IoErrorKind) -> Swift.Bool
	@inlinable public static func > (a: IoErrorKind, b: IoErrorKind) -> Swift.Bool
	@inlinable public static func >= (a: IoErrorKind, b: IoErrorKind) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public struct Core: Sendable {
	public var id: Swift.UInt32
	@inlinable public init(id: Swift.UInt32)
}
public struct Rung: Sendable, CustomDebugStringConvertible, Equatable, Comparable {
	public var n: Swift.UInt64
	@inlinable public init(n: Swift.UInt64)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Rung, b: Rung) -> Swift.Bool
	@inlinable public static func < (a: Rung, b: Rung) -> Swift.Bool
	@inlinable public static func <= (a: Rung, b: Rung) -> Swift.Bool
	@inlinable public static func > (a: Rung, b: Rung) -> Swift.Bool
	@inlinable public static func >= (a: Rung, b: Rung) -> Swift.Bool
}
public enum Choice: Sendable {
	case empty
	case picked(Mark)
}
public enum Array_: Sendable {
	case u8x4(Swift.UInt8)
}
public enum Platform: Sendable {
	case wasm(bits: Swift.UInt32)
	case native(Swift.UInt32)
}
public enum Placement: Sendable {
	case anywhere
	case pinned(Core)
}
public enum Shape: Sendable, CustomDebugStringConvertible, Equatable {
	case circle
	case square
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Shape, b: Shape) -> Swift.Bool
	@inlinable public static func valueOf(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Shape?
	@inlinable public static var ALL: [Shape] { get }
	@inlinable public static var BOTH: FixedArray2<Shape> { get }
}
public enum Event: Sendable, CustomDebugStringConvertible, Equatable {
	case moved(Point)
	case named(name: Swift.String)
	case done
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Event, b: Event) -> Swift.Bool
}
public enum Clash: Sendable, CustomDebugStringConvertible, Equatable {
	case point(Point)
	case shape(Shape)
	case event(Event)
	case double(Swift.Double)
	case float(Swift.Float)
	case string(Swift.String)
	case int(Swift.Int32)
	case boolean(Swift.Bool)
	case native(Swift.UInt32)
	case bytes(Bytes)
	case any
	case unit
	case waker
	case mut
	case pair(Swift.UInt8, Swift.UInt8)
	case stamp(Swift.Int64)
	case moment(Moment)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Clash, b: Clash) -> Swift.Bool
	@inlinable public func point() throws(CheckError) -> Point?
	@inlinable public static func of(_ value: Swift.Double) -> Clash
	@inlinable public func bytes() throws(CheckError) -> Bytes
	@inlinable public func reading(_ kotlin: Swift.UInt32) throws(CheckError) -> Reading
	@inlinable public static func listed(_ java: [Swift.UInt32], _ kotlin: inout RefMut<Swift.UInt32>) throws(CheckError) -> [[Swift.UInt32]]
	@inlinable nonisolated(nonsending) public static func after(_ first: @escaping @Sendable () async -> Void, _ kotlin: Swift.Double) async throws -> Clash
	@inlinable public func joined(_ lent: borrowing some View_api_bytes_arg & ~Copyable & ~Escapable, _ owned: Bytes, _ maybe: Bytes?) throws(CheckError) -> Bytes
	@inlinable nonisolated(nonsending) public func tagged(_ tag: borrowing Ref<RustStr>) async throws -> Swift.String
	@inlinable public func stamp(_ kotlin: Swift.UInt64) throws(CheckError) -> Stamp
	@inlinable public func moment(_ kotlin: Swift.UInt64) throws(CheckError) -> Moment
	@inlinable public static func at(_ api: Point) -> Clash
	@inlinable public func describe(_ text: borrowing some View_api_str_arg & ~Copyable & ~Escapable, _ n: Swift.UInt32, _ shape: Shape, _ out: inout RefMut<Swift.UInt32>) throws(CheckError) -> Swift.String
}
public enum Stage: Sendable, CustomDebugStringConvertible, Equatable {
	case init_(Swift.UInt32)
	case done
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Stage, b: Stage) -> Swift.Bool
}
public enum Error: Sendable, CustomStringConvertible, CustomDebugStringConvertible, Equatable {
	case underflow(by: Swift.UInt64)
	case overflow
	@inlinable public var description: Swift.String { get }
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Error, b: Error) -> Swift.Bool
}
public enum Status: Sendable, CustomDebugStringConvertible, Equatable {
	case moved
	case kept
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Status, b: Status) -> Swift.Bool
}
public enum Badging {
	case blank
	case badge(Badge)
	@inlinable public static func `default`() -> Badging
	@inlinable public func badge() throws(CheckError) -> Badge?
	@inlinable public func onOwnThread() throws(CheckError) -> Swift.Bool
	@inlinable public func local() throws(CheckError) -> Local
}
public enum ByteItem: Sendable {
	case empty
	case data(Bytes)
}
public enum Labelled: Sendable, CustomDebugStringConvertible, Equatable {
	case tagged(tag: Swift.UInt32)
	case bare
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Labelled, b: Labelled) -> Swift.Bool
}
public enum Family: Sendable, CustomDebugStringConvertible, Equatable {
	case native
	case wasm
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Family, b: Family) -> Swift.Bool
}
public enum VecClashTone: Sendable, CustomDebugStringConvertible, Equatable {
	case error
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: VecClashTone, b: VecClashTone) -> Swift.Bool
}
public enum B: Sendable, CustomDebugStringConvertible, Equatable {
	case one
	case two(Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: B, b: B) -> Swift.Bool
}
public enum Builtin: Sendable, Equatable {
	case any([Swift.Int32])
	case boolean(Swift.Double)
	case int(Swift.Double)
	case native(Swift.Double)
	@inlinable public static func == (a: Builtin, b: Builtin) -> Swift.Bool
}
public enum Rank: Sendable, CustomDebugStringConvertible, Equatable, Comparable {
	case unranked
	case ranked(compare: Swift.UInt8, partialCompare: Swift.UInt8, compareTo: Swift.UInt8, partialCompareTo: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Rank, b: Rank) -> Swift.Bool
	@inlinable public static func < (a: Rank, b: Rank) -> Swift.Bool
	@inlinable public static func <= (a: Rank, b: Rank) -> Swift.Bool
	@inlinable public static func > (a: Rank, b: Rank) -> Swift.Bool
	@inlinable public static func >= (a: Rank, b: Rank) -> Swift.Bool
}
public enum Tier: Sendable, CustomDebugStringConvertible, Equatable, Comparable {
	case low
	case high
	case compareTo
	case partialCompareTo
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Tier, b: Tier) -> Swift.Bool
	@inlinable public static func < (a: Tier, b: Tier) -> Swift.Bool
	@inlinable public static func <= (a: Tier, b: Tier) -> Swift.Bool
	@inlinable public static func > (a: Tier, b: Tier) -> Swift.Bool
	@inlinable public static func >= (a: Tier, b: Tier) -> Swift.Bool
}
public enum Lamp: Sendable, CustomDebugStringConvertible, Equatable {
	case off
	case on(level: Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Lamp, b: Lamp) -> Swift.Bool
	@inlinable public mutating func toggle() throws(CheckError) -> Swift.Bool
}
public enum Marks: Sendable, CustomDebugStringConvertible, Equatable {
	case blank
	case cells([Cell])
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: Marks, b: Marks) -> Swift.Bool
}
public enum TagChoice: Sendable, Hashable {
	case left(Swift.UInt32)
	case right(Swift.UInt32)
	@inlinable public static func == (a: TagChoice, b: TagChoice) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public enum TagAlias: Sendable, Hashable {
	case first
	case second
	@inlinable public static func == (a: TagAlias, b: TagAlias) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public enum ClashCandidate: Sendable, CustomDebugStringConvertible, Equatable {
	case none
	case match(Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashCandidate, b: ClashCandidate) -> Swift.Bool
}
public enum ClashLevel: Sendable, CustomDebugStringConvertible, Equatable {
	case default_
	case debug
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashLevel, b: ClashLevel) -> Swift.Bool
	@inlinable public static func `default`() -> ClashLevel
	@inlinable public func index() -> Swift.UInt8
}
public enum ClashTag: Sendable, CustomDebugStringConvertible, Equatable {
	case application(number: Swift.UInt32)
	case `private`(number: Swift.UInt32)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashTag, b: ClashTag) -> Swift.Bool
	@inlinable public func number() -> Swift.UInt32
}
public enum ClashOp: Sendable, CustomDebugStringConvertible, Equatable {
	case delete_
	case delete
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashOp, b: ClashOp) -> Swift.Bool
}
public enum ClashChange: Sendable, CustomDebugStringConvertible, Equatable {
	case set(new_: Swift.UInt8, new: Swift.UInt8)
	case clear
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashChange, b: ClashChange) -> Swift.Bool
}
public enum ClashTank: Sendable, CustomDebugStringConvertible, Equatable {
	case tOutput(Swift.UInt8)
	case empty
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashTank, b: ClashTank) -> Swift.Bool
	@inlinable nonisolated(nonsending) public static func awaited<T: Sendable>(_ future: @escaping @Sendable () async throws -> T) async throws -> T
}
public enum ClashShift: Sendable, CustomDebugStringConvertible, Equatable {
	case up(Swift.UInt8)
	case down
	case tag(Swift.UInt8)
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: ClashShift, b: ClashShift) -> Swift.Bool
}
public enum Level: Sendable, CustomStringConvertible, Hashable, Comparable {
	case error
	case warn
	case info
	case debug
	case trace
	@inlinable public var description: Swift.String { get }
	@inlinable public static func == (a: Level, b: Level) -> Swift.Bool
	@inlinable public static func < (a: Level, b: Level) -> Swift.Bool
	@inlinable public static func <= (a: Level, b: Level) -> Swift.Bool
	@inlinable public static func > (a: Level, b: Level) -> Swift.Bool
	@inlinable public static func >= (a: Level, b: Level) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public protocol BoardRef: ~Copyable {
	func _withBoard<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Board_ref) throws -> R) throws -> R
}
public protocol BoardRefMut: BoardRef, ~Copyable {
	mutating func _withBoardMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Board_mut) throws -> R) throws -> R
}
extension Board: BoardRefMut {
	@inlinable public func _withBoard<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Board_ref) throws -> R) throws -> R
	@inlinable public func _withBoardMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Board_mut) throws -> R) throws -> R
}
extension Ref: BoardRef where T == Board {
	@inlinable public func _withBoard<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Board_ref) throws -> R) throws -> R
}
extension RefMut: BoardRef, BoardRefMut where T == Board {
	@inlinable public func _withBoard<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Board_ref) throws -> R) throws -> R
	@inlinable public mutating func _withBoardMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Board_mut) throws -> R) throws -> R
}
extension BoardRef where Self: ~Copyable {}
extension BoardRefMut where Self: ~Copyable {}
extension BoardRef where Self: ~Copyable {
	@inlinable public func ranked() throws(CheckError) -> UniqueArray<Tuple2<Swift.String, Counter>>
}
extension BoardRef where Self: ~Copyable {
	@inlinable public func best() throws(CheckError) -> Counter
}
public struct Board: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ counters: consuming UniqueArray<Tuple2<Swift.String, Counter>>) throws(CheckError) -> Board
	@inlinable public consuming func intoCounters() throws(CheckError) -> UniqueArray<Tuple2<Swift.String, Counter>>
}
public struct Tab: ~Copyable, @unchecked Sendable {
	@inlinable public func ledgerGet() throws(CheckError) -> Ledger
	@inlinable public var labelGet: Swift.String { get }
}
public struct Receipt: ~Copyable, @unchecked Sendable {
	@inlinable public func clone() throws(CheckError) -> Receipt
	@inlinable public func count() throws(CheckError) -> Swift.UInt32
}
public struct Draft: ~Copyable {
	@inlinable public func edited() throws(CheckError) -> Swift.Bool
	@inlinable public func describe() throws(CheckError) -> Swift.String
	@inlinable public consuming func commit() throws(CheckError) -> Swift.UInt32
	@inlinable public var titleGet: Swift.String { get }
	@inlinable public mutating func titleSet(_ value: Swift.String) throws(CheckError)
	@inlinable public func lines() throws(CheckError) -> Swift.UInt32
	@inlinable public mutating func write(_ line: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError)
}
public struct FiledReceipt: ~Copyable, @unchecked Sendable {
	@inlinable public func clone() throws(CheckError) -> FiledReceipt
	@inlinable public func count() throws(CheckError) -> Swift.UInt32
}
public protocol PadU16Ref: ~Copyable {
	func _withPadU16<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u16_ref) throws -> R) throws -> R
}
public protocol PadU16RefMut: PadU16Ref, ~Copyable {
	mutating func _withPadU16Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u16_mut) throws -> R) throws -> R
}
extension PadU16: PadU16RefMut {
	@inlinable public func _withPadU16<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u16_ref) throws -> R) throws -> R
	@inlinable public func _withPadU16Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u16_mut) throws -> R) throws -> R
}
extension Ref: PadU16Ref where T == PadU16 {
	@inlinable public func _withPadU16<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u16_ref) throws -> R) throws -> R
}
extension RefMut: PadU16Ref, PadU16RefMut where T == PadU16 {
	@inlinable public func _withPadU16<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u16_ref) throws -> R) throws -> R
	@inlinable public mutating func _withPadU16Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u16_mut) throws -> R) throws -> R
}
extension PadU16Ref where Self: ~Copyable {}
extension PadU16RefMut where Self: ~Copyable {}
extension PadU16Ref where Self: ~Copyable {
	@inlinable public func tag() throws(CheckError) -> Swift.UInt16
}
extension PadU16Ref where Self: ~Copyable {
	@inlinable public func title() throws(CheckError) -> Swift.UInt16
}
extension PadU16Ref where Self: ~Copyable {
	@inlinable public var titleGet: Ref<RustValue_api_string> { get }
}
extension PadU16Ref where Self: ~Copyable {
	@inlinable public func lines() throws(CheckError) -> Swift.UInt32
}
extension PadU16Ref where Self: ~Copyable {
	@inlinable public func describe() throws(CheckError) -> Swift.String
}
public struct PadU16: ~Copyable, @unchecked Sendable {
	@inlinable public static func wide() -> PadU16
}
public protocol PadU8Ref: ~Copyable {
	func _withPadU8<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u8_ref) throws -> R) throws -> R
}
public protocol PadU8RefMut: PadU8Ref, ~Copyable {
	mutating func _withPadU8Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u8_mut) throws -> R) throws -> R
}
extension PadU8: PadU8RefMut {
	@inlinable public func _withPadU8<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u8_ref) throws -> R) throws -> R
	@inlinable public func _withPadU8Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u8_mut) throws -> R) throws -> R
}
extension Ref: PadU8Ref where T == PadU8 {
	@inlinable public func _withPadU8<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u8_ref) throws -> R) throws -> R
}
extension RefMut: PadU8Ref, PadU8RefMut where T == PadU8 {
	@inlinable public func _withPadU8<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u8_ref) throws -> R) throws -> R
	@inlinable public mutating func _withPadU8Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pad_u8_mut) throws -> R) throws -> R
}
extension PadU8Ref where Self: ~Copyable {}
extension PadU8RefMut where Self: ~Copyable {}
extension PadU8Ref where Self: ~Copyable {
	@inlinable public func describe() throws(CheckError) -> Swift.String
}
extension PadU8Ref where Self: ~Copyable {
	@inlinable public var titleGet: Ref<RustValue_api_string> { get }
}
extension PadU8Ref where Self: ~Copyable {
	@inlinable public func lines() throws(CheckError) -> Swift.UInt32
}
public struct PadU8: ~Copyable, @unchecked Sendable {
	@inlinable public static func small() -> PadU8
}
public protocol LayeredRef: ~Copyable {
	func _withLayered<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Layered_ref) throws -> R) throws -> R
}
public protocol LayeredRefMut: LayeredRef, ~Copyable {
	mutating func _withLayeredMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Layered_mut) throws -> R) throws -> R
}
extension Layered: LayeredRefMut {
	@inlinable public func _withLayered<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Layered_ref) throws -> R) throws -> R
	@inlinable public func _withLayeredMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Layered_mut) throws -> R) throws -> R
}
extension Ref: LayeredRef where T == Layered {
	@inlinable public func _withLayered<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Layered_ref) throws -> R) throws -> R
}
extension RefMut: LayeredRef, LayeredRefMut where T == Layered {
	@inlinable public func _withLayered<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Layered_ref) throws -> R) throws -> R
	@inlinable public mutating func _withLayeredMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Layered_mut) throws -> R) throws -> R
}
extension LayeredRef where Self: ~Copyable {}
extension LayeredRefMut where Self: ~Copyable {}
extension LayeredRef where Self: ~Copyable {
	@inlinable public var titleGet: Ref<RustValue_api_string> { get }
}
extension LayeredRef where Self: ~Copyable {
	@inlinable public func lines() throws(CheckError) -> Swift.UInt32
}
public struct Layered: ~Copyable, @unchecked Sendable {
	@inlinable public static func new() -> Layered
}
public protocol MarkerRef: ~Copyable {
	func _withMarker<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Marker_ref) throws -> R) throws -> R
}
public protocol MarkerRefMut: MarkerRef, ~Copyable {
	mutating func _withMarkerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Marker_mut) throws -> R) throws -> R
}
extension Marker: MarkerRefMut {
	@inlinable public func _withMarker<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Marker_ref) throws -> R) throws -> R
	@inlinable public func _withMarkerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Marker_mut) throws -> R) throws -> R
}
extension Ref: MarkerRef where T == Marker {
	@inlinable public func _withMarker<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Marker_ref) throws -> R) throws -> R
}
extension RefMut: MarkerRef, MarkerRefMut where T == Marker {
	@inlinable public func _withMarker<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Marker_ref) throws -> R) throws -> R
	@inlinable public mutating func _withMarkerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Marker_mut) throws -> R) throws -> R
}
extension MarkerRef where Self: ~Copyable {}
extension MarkerRefMut where Self: ~Copyable {}
extension MarkerRef where Self: ~Copyable {
	@inlinable public func label() throws(CheckError) -> Swift.String
}
extension MarkerRef where Self: ~Copyable {
	@inlinable public func x() throws(CheckError) -> Swift.Int32
}
extension MarkerRef where Self: ~Copyable {
	@inlinable public var xGet: Swift.Int32 { get }
}
extension MarkerRefMut where Self: ~Copyable {
	@inlinable public mutating func xSet(_ value: Swift.Int32) throws(CheckError)
}
extension MarkerRef where Self: ~Copyable {
	@inlinable public var yGet: Swift.Int32 { get }
}
extension MarkerRefMut where Self: ~Copyable {
	@inlinable public mutating func ySet(_ value: Swift.Int32) throws(CheckError)
}
extension MarkerRef where Self: ~Copyable {
	@inlinable public func offset(_ dx: Swift.Int32, _ dy: Swift.Int32) throws(CheckError) -> Point
}
public struct Marker: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ label: borrowing some View_api_str_arg & ~Copyable & ~Escapable, _ x: Swift.Int32, _ y: Swift.Int32) throws(CheckError) -> Marker
	@inlinable public static func y() -> Swift.Int32
}
public protocol BatchRef: ~Copyable {
	func _withBatch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_ref) throws -> R) throws -> R
}
public protocol BatchRefMut: BatchRef, ~Copyable {
	mutating func _withBatchMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_mut) throws -> R) throws -> R
}
extension Batch: BatchRefMut {
	@inlinable public func _withBatch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_ref) throws -> R) throws -> R
	@inlinable public func _withBatchMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_mut) throws -> R) throws -> R
}
extension Ref: BatchRef where T == Batch {
	@inlinable public func _withBatch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_ref) throws -> R) throws -> R
}
extension RefMut: BatchRef, BatchRefMut where T == Batch {
	@inlinable public func _withBatch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_ref) throws -> R) throws -> R
	@inlinable public mutating func _withBatchMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_mut) throws -> R) throws -> R
}
extension BatchRef where Self: ~Copyable {}
extension BatchRefMut where Self: ~Copyable {}
extension BatchRefMut where Self: ~Copyable {
	@inlinable public mutating func push(_ v: Swift.UInt32) throws(CheckError) -> Swift.Bool
}
extension BatchRef where Self: ~Copyable {
	@inlinable public func capacity() throws(CheckError) -> Swift.UInt
}
public struct Batch: ~Copyable, @unchecked Sendable {
	@inlinable public static func new() -> Batch
}
public protocol Batch2Ref: ~Copyable {
	func _withBatch2<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_2_ref) throws -> R) throws -> R
}
public protocol Batch2RefMut: Batch2Ref, ~Copyable {
	mutating func _withBatch2Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_2_mut) throws -> R) throws -> R
}
extension Batch2: Batch2RefMut {
	@inlinable public func _withBatch2<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_2_ref) throws -> R) throws -> R
	@inlinable public func _withBatch2Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_2_mut) throws -> R) throws -> R
}
extension Ref: Batch2Ref where T == Batch2 {
	@inlinable public func _withBatch2<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_2_ref) throws -> R) throws -> R
}
extension RefMut: Batch2Ref, Batch2RefMut where T == Batch2 {
	@inlinable public func _withBatch2<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_2_ref) throws -> R) throws -> R
	@inlinable public mutating func _withBatch2Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Batch_2_mut) throws -> R) throws -> R
}
extension Batch2Ref where Self: ~Copyable {}
extension Batch2RefMut where Self: ~Copyable {}
extension Batch2RefMut where Self: ~Copyable {
	@inlinable public mutating func push(_ v: Swift.UInt32) throws(CheckError) -> Swift.Bool
}
extension Batch2Ref where Self: ~Copyable {
	@inlinable public func capacity() throws(CheckError) -> Swift.UInt
}
public struct Batch2: ~Copyable, @unchecked Sendable {
	@inlinable public static func new() -> Batch2
}
public protocol WaiterRef: ~Copyable {
	func _withWaiter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Waiter_ref) throws -> R) throws -> R
}
public protocol WaiterRefMut: WaiterRef, ~Copyable {
	mutating func _withWaiterMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Waiter_mut) throws -> R) throws -> R
}
extension Waiter: WaiterRefMut {
	@inlinable public func _withWaiter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Waiter_ref) throws -> R) throws -> R
	@inlinable public func _withWaiterMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Waiter_mut) throws -> R) throws -> R
}
extension Ref: WaiterRef where T == Waiter {
	@inlinable public func _withWaiter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Waiter_ref) throws -> R) throws -> R
}
extension RefMut: WaiterRef, WaiterRefMut where T == Waiter {
	@inlinable public func _withWaiter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Waiter_ref) throws -> R) throws -> R
	@inlinable public mutating func _withWaiterMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Waiter_mut) throws -> R) throws -> R
}
extension WaiterRef where Self: ~Copyable {}
extension WaiterRefMut where Self: ~Copyable {}
extension WaiterRef where Self: ~Copyable {
	@inlinable public func waker() throws(CheckError) -> @Sendable () -> Void
}
extension WaiterRef where Self: ~Copyable {
	@inlinable public func context() throws(CheckError) -> @Sendable () -> Void
}
public struct Waiter: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ waker: @escaping @Sendable () -> Void) -> Waiter
	@inlinable nonisolated(nonsending) public static func pollFuture(_ future: @escaping @Sendable () async -> Void) async throws
}
public protocol FeedRef: ~Copyable {
	func _withFeed<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Feed_ref) throws -> R) throws -> R
}
public protocol FeedRefMut: FeedRef, ~Copyable {
	mutating func _withFeedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Feed_mut) throws -> R) throws -> R
}
extension Feed: FeedRefMut {
	@inlinable public func _withFeed<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Feed_ref) throws -> R) throws -> R
	@inlinable public func _withFeedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Feed_mut) throws -> R) throws -> R
}
extension Ref: FeedRef where T == Feed {
	@inlinable public func _withFeed<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Feed_ref) throws -> R) throws -> R
}
extension RefMut: FeedRef, FeedRefMut where T == Feed {
	@inlinable public func _withFeed<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Feed_ref) throws -> R) throws -> R
	@inlinable public mutating func _withFeedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Feed_mut) throws -> R) throws -> R
}
extension FeedRef where Self: ~Copyable {}
extension FeedRefMut where Self: ~Copyable {}
extension FeedRefMut where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public mutating func next() async throws -> Bytes?
}
public final class FeedStream: Swift.AsyncSequence {
	public typealias Element = Bytes
	public typealias Failure = any Swift.Error
	@inlinable public func makeAsyncIterator() -> AsyncIterator
	@inlinable nonisolated(nonsending) public func next() async throws -> Bytes?
	public struct AsyncIterator: Swift.AsyncIteratorProtocol {
		@inlinable nonisolated(nonsending) public mutating func next() async throws -> Bytes?
		@inlinable public mutating func next(isolation actor: isolated (any Swift.Actor)?) async throws -> Bytes?
	}
}
public struct Feed: ~Copyable, @unchecked Sendable {
	@inlinable public consuming func stream() -> FeedStream
}
public protocol CountdownRef: ~Copyable {
	func _withCountdown<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Countdown_ref) throws -> R) throws -> R
}
public protocol CountdownRefMut: CountdownRef, ~Copyable {
	mutating func _withCountdownMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Countdown_mut) throws -> R) throws -> R
}
extension Countdown: CountdownRefMut {
	@inlinable public func _withCountdown<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Countdown_ref) throws -> R) throws -> R
	@inlinable public func _withCountdownMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Countdown_mut) throws -> R) throws -> R
}
extension Ref: CountdownRef where T == Countdown {
	@inlinable public func _withCountdown<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Countdown_ref) throws -> R) throws -> R
}
extension RefMut: CountdownRef, CountdownRefMut where T == Countdown {
	@inlinable public func _withCountdown<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Countdown_ref) throws -> R) throws -> R
	@inlinable public mutating func _withCountdownMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Countdown_mut) throws -> R) throws -> R
}
extension CountdownRef where Self: ~Copyable {}
extension CountdownRefMut where Self: ~Copyable {}
extension CountdownRefMut where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public mutating func next() async throws -> Swift.UInt32?
}
public final class CountdownStream: Swift.AsyncSequence {
	public typealias Element = Swift.UInt32
	public typealias Failure = any Swift.Error
	@inlinable public func makeAsyncIterator() -> AsyncIterator
	@inlinable nonisolated(nonsending) public func next() async throws -> Swift.UInt32?
	public struct AsyncIterator: Swift.AsyncIteratorProtocol {
		@inlinable nonisolated(nonsending) public mutating func next() async throws -> Swift.UInt32?
		@inlinable public mutating func next(isolation actor: isolated (any Swift.Actor)?) async throws -> Swift.UInt32?
	}
}
public struct Countdown: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ from: Swift.UInt32) -> Countdown
	@inlinable public static func told(_ from: Swift.UInt32, _ log: any Log) -> Countdown
	@inlinable public consuming func stream() -> CountdownStream
}
public protocol RetiredRef: ~Copyable {
	func _withRetired<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retired_ref) throws -> R) throws -> R
}
public protocol RetiredRefMut: RetiredRef, ~Copyable {
	mutating func _withRetiredMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retired_mut) throws -> R) throws -> R
}
extension Retired: RetiredRefMut {
	@inlinable public func _withRetired<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retired_ref) throws -> R) throws -> R
	@inlinable public func _withRetiredMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retired_mut) throws -> R) throws -> R
}
extension Ref: RetiredRef where T == Retired {
	@inlinable public func _withRetired<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retired_ref) throws -> R) throws -> R
}
extension RefMut: RetiredRef, RetiredRefMut where T == Retired {
	@inlinable public func _withRetired<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retired_ref) throws -> R) throws -> R
	@inlinable public mutating func _withRetiredMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retired_mut) throws -> R) throws -> R
}
extension RetiredRef where Self: ~Copyable {}
extension RetiredRefMut where Self: ~Copyable {}
extension RetiredRefMut where Self: ~Copyable {
	@available(*, deprecated, message: "count with `Countdown`") @inlinable nonisolated(nonsending) public mutating func next() async throws -> Swift.UInt32?
}
@available(*, deprecated, message: "count with `Countdown`") public final class RetiredStream: Swift.AsyncSequence {
	public typealias Element = Swift.UInt32
	public typealias Failure = any Swift.Error
	@inlinable public func makeAsyncIterator() -> AsyncIterator
	@inlinable nonisolated(nonsending) public func next() async throws -> Swift.UInt32?
	public struct AsyncIterator: Swift.AsyncIteratorProtocol {
		@inlinable nonisolated(nonsending) public mutating func next() async throws -> Swift.UInt32?
		@inlinable public mutating func next(isolation actor: isolated (any Swift.Actor)?) async throws -> Swift.UInt32?
	}
}
public struct Retired: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ from: Swift.UInt32) -> Retired
	@available(*, deprecated, message: "count with `Countdown`") @inlinable public consuming func stream() -> RetiredStream
}
public protocol FolioRef: ~Copyable {
	func _withFolio<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Folio_ref) throws -> R) throws -> R
}
public protocol FolioRefMut: FolioRef, ~Copyable {
	mutating func _withFolioMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Folio_mut) throws -> R) throws -> R
}
extension Folio: FolioRefMut {
	@inlinable public func _withFolio<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Folio_ref) throws -> R) throws -> R
	@inlinable public func _withFolioMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Folio_mut) throws -> R) throws -> R
}
extension Ref: FolioRef where T == Folio {
	@inlinable public func _withFolio<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Folio_ref) throws -> R) throws -> R
}
extension RefMut: FolioRef, FolioRefMut where T == Folio {
	@inlinable public func _withFolio<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Folio_ref) throws -> R) throws -> R
	@inlinable public mutating func _withFolioMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Folio_mut) throws -> R) throws -> R
}
extension FolioRef where Self: ~Copyable {}
extension FolioRefMut where Self: ~Copyable {}
extension FolioRef where Self: ~Copyable {
	@inlinable public var pageGet: Swift.UInt16 { get }
}
extension FolioRefMut where Self: ~Copyable {
	@inlinable public mutating func pageSet(_ value: Swift.UInt16) throws(CheckError)
}
extension FolioRef where Self: ~Copyable {
	@inlinable public var titleGet: Swift.String { get }
}
extension FolioRefMut where Self: ~Copyable {
	@inlinable public mutating func titleSet(_ value: Swift.String) throws(CheckError)
}
extension FolioRef where Self: ~Copyable {
	@inlinable public var noteGet: Swift.String? { get }
}
extension FolioRefMut where Self: ~Copyable {
	@inlinable public mutating func noteSet(_ value: Swift.String?) throws(CheckError)
}
extension FolioRef where Self: ~Copyable {
	@inlinable public func haspGet() throws(CheckError) -> Ref<Hasp>
}
extension FolioRefMut where Self: ~Copyable {
	@inlinable public mutating func haspSet(_ value: consuming Hasp) throws(CheckError)
}
extension FolioRef where Self: ~Copyable {
	@inlinable public func dockGet() throws(CheckError) -> Ref<Hasp>
}
extension FolioRef where Self: ~Copyable {
	@inlinable public func seed() throws(CheckError) -> Swift.UInt8
}
public struct Folio: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ page: Swift.UInt16, _ title: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Folio
}
public protocol MoorRef: ~Copyable {
	func _withMoor<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Moor_ref) throws -> R) throws -> R
}
public protocol MoorRefMut: MoorRef, ~Copyable {
	mutating func _withMoorMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Moor_mut) throws -> R) throws -> R
}
extension Moor: MoorRefMut {
	@inlinable public func _withMoor<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Moor_ref) throws -> R) throws -> R
	@inlinable public func _withMoorMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Moor_mut) throws -> R) throws -> R
}
extension Ref: MoorRef where T == Moor {
	@inlinable public func _withMoor<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Moor_ref) throws -> R) throws -> R
}
extension RefMut: MoorRef, MoorRefMut where T == Moor {
	@inlinable public func _withMoor<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Moor_ref) throws -> R) throws -> R
	@inlinable public mutating func _withMoorMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Moor_mut) throws -> R) throws -> R
}
extension MoorRef where Self: ~Copyable {}
extension MoorRefMut where Self: ~Copyable {}
extension MoorRef where Self: ~Copyable {
	@inlinable public func haspGet() throws(CheckError) -> Ref<Hasp>
}
extension MoorRefMut where Self: ~Copyable {
	@inlinable public mutating func reset() throws(CheckError)
}
public struct Moor: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ set: Swift.Bool) -> Moor
}
public protocol LoggerRef: ~Copyable {
	func _withLogger<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Logger_ref) throws -> R) throws -> R
}
public protocol LoggerRefMut: LoggerRef, ~Copyable {
	mutating func _withLoggerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Logger_mut) throws -> R) throws -> R
}
extension Logger: LoggerRefMut {
	@inlinable public func _withLogger<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Logger_ref) throws -> R) throws -> R
	@inlinable public func _withLoggerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Logger_mut) throws -> R) throws -> R
}
extension Ref: LoggerRef where T == Logger {
	@inlinable public func _withLogger<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Logger_ref) throws -> R) throws -> R
}
extension RefMut: LoggerRef, LoggerRefMut where T == Logger {
	@inlinable public func _withLogger<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Logger_ref) throws -> R) throws -> R
	@inlinable public mutating func _withLoggerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Logger_mut) throws -> R) throws -> R
}
extension LoggerRef where Self: ~Copyable {}
extension LoggerRefMut where Self: ~Copyable {}
extension LoggerRef where Self: ~Copyable {
	@inlinable public func write(_ line: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.Bool
}
extension LoggerRef where Self: ~Copyable {
	@inlinable public func writeFromThread(_ line: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.Bool
}
public struct Logger: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ sink: any Log) -> Logger
}
public protocol JournalRef: ~Copyable {
	func _withJournal<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Journal_ref) throws -> R) throws -> R
}
public protocol JournalRefMut: JournalRef, ~Copyable {
	mutating func _withJournalMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Journal_mut) throws -> R) throws -> R
}
extension Journal: JournalRefMut {
	@inlinable public func _withJournal<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Journal_ref) throws -> R) throws -> R
	@inlinable public func _withJournalMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Journal_mut) throws -> R) throws -> R
}
extension Ref: JournalRef where T == Journal {
	@inlinable public func _withJournal<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Journal_ref) throws -> R) throws -> R
}
extension RefMut: JournalRef, JournalRefMut where T == Journal {
	@inlinable public func _withJournal<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Journal_ref) throws -> R) throws -> R
	@inlinable public mutating func _withJournalMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Journal_mut) throws -> R) throws -> R
}
extension JournalRef where Self: ~Copyable {}
extension JournalRefMut where Self: ~Copyable {}
extension JournalRefMut where Self: ~Copyable {
	@inlinable public mutating func redirect(_ sink: any Log) throws(CheckError)
}
extension JournalRef where Self: ~Copyable {
	@inlinable public func write(_ line: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.Bool
}
public struct Journal: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ sink: any Log) -> Journal
}
public protocol EpilogueRef: ~Copyable {
	func _withEpilogue<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Epilogue_ref) throws -> R) throws -> R
}
public protocol EpilogueRefMut: EpilogueRef, ~Copyable {
	mutating func _withEpilogueMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Epilogue_mut) throws -> R) throws -> R
}
extension Epilogue: EpilogueRefMut {
	@inlinable public func _withEpilogue<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Epilogue_ref) throws -> R) throws -> R
	@inlinable public func _withEpilogueMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Epilogue_mut) throws -> R) throws -> R
}
extension Ref: EpilogueRef where T == Epilogue {
	@inlinable public func _withEpilogue<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Epilogue_ref) throws -> R) throws -> R
}
extension RefMut: EpilogueRef, EpilogueRefMut where T == Epilogue {
	@inlinable public func _withEpilogue<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Epilogue_ref) throws -> R) throws -> R
	@inlinable public mutating func _withEpilogueMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Epilogue_mut) throws -> R) throws -> R
}
extension EpilogueRef where Self: ~Copyable {}
extension EpilogueRefMut where Self: ~Copyable {}
extension EpilogueRefMut where Self: ~Copyable {
	@inlinable public mutating func redirect(_ sink: any Log) throws(CheckError)
}
public struct Epilogue: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ sink: any Log, _ id: Swift.UInt32) -> Epilogue
}
public protocol WrappedRef: ~Copyable {
	func _withWrapped<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Wrapped_ref) throws -> R) throws -> R
}
public protocol WrappedRefMut: WrappedRef, ~Copyable {
	mutating func _withWrappedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Wrapped_mut) throws -> R) throws -> R
}
extension Wrapped: WrappedRefMut {
	@inlinable public func _withWrapped<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Wrapped_ref) throws -> R) throws -> R
	@inlinable public func _withWrappedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Wrapped_mut) throws -> R) throws -> R
}
extension Ref: WrappedRef where T == Wrapped {
	@inlinable public func _withWrapped<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Wrapped_ref) throws -> R) throws -> R
}
extension RefMut: WrappedRef, WrappedRefMut where T == Wrapped {
	@inlinable public func _withWrapped<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Wrapped_ref) throws -> R) throws -> R
	@inlinable public mutating func _withWrappedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Wrapped_mut) throws -> R) throws -> R
}
extension WrappedRef where Self: ~Copyable {}
extension WrappedRefMut where Self: ~Copyable {}
extension WrappedRef where Self: ~Copyable {
	@inlinable public var nGet: Swift.UInt64 { get }
}
extension WrappedRefMut where Self: ~Copyable {
	@inlinable public mutating func nSet(_ value: Swift.UInt64) throws(CheckError)
}
extension WrappedRef where Self: ~Copyable {
	@inlinable public var onGet: Swift.Bool { get }
}
extension WrappedRefMut where Self: ~Copyable {
	@inlinable public mutating func onSet(_ value: Swift.Bool) throws(CheckError)
}
extension WrappedRef where Self: ~Copyable {
	@inlinable public func count() throws(CheckError) -> Swift.UInt64
}
extension WrappedRefMut where Self: ~Copyable {
	@inlinable public mutating func recount(_ n: Swift.UInt64) throws(CheckError)
}
extension WrappedRef where Self: ~Copyable {
	@inlinable public func steps() throws(CheckError) -> Swift.UInt64
}
extension WrappedRef where Self: ~Copyable {
	@inlinable public func locals() throws(CheckError) -> Swift.UInt32
}
extension WrappedRef where Self: ~Copyable {
	@inlinable public func visit() throws(CheckError) -> Swift.UInt32
}
extension WrappedRef where Self: ~Copyable {
	@inlinable public func again() throws(CheckError) -> Plain
}
extension WrappedRef where Self: ~Copyable {
	@inlinable public func againIfOn() throws(CheckError) -> Plain?
}
extension WrappedRef where Self: ~Copyable {
	@inlinable public func fields() throws(CheckError) -> PlainFields
}
extension WrappedRef where Self: ~Copyable {
	@inlinable public func state() throws(CheckError) -> PlainState
}
extension WrappedRef where Self: ~Copyable {
	@inlinable public func beside(_ text: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> FixedArray2<Swift.UInt64>
}
public struct Wrapped: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ n: Swift.UInt64) -> Wrapped
}
public protocol RelabeledRef: ~Copyable {
	func _withRelabeled<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Relabeled_ref) throws -> R) throws -> R
}
public protocol RelabeledRefMut: RelabeledRef, ~Copyable {
	mutating func _withRelabeledMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Relabeled_mut) throws -> R) throws -> R
}
extension Relabeled: RelabeledRefMut {
	@inlinable public func _withRelabeled<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Relabeled_ref) throws -> R) throws -> R
	@inlinable public func _withRelabeledMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Relabeled_mut) throws -> R) throws -> R
}
extension Ref: RelabeledRef where T == Relabeled {
	@inlinable public func _withRelabeled<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Relabeled_ref) throws -> R) throws -> R
}
extension RefMut: RelabeledRef, RelabeledRefMut where T == Relabeled {
	@inlinable public func _withRelabeled<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Relabeled_ref) throws -> R) throws -> R
	@inlinable public mutating func _withRelabeledMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Relabeled_mut) throws -> R) throws -> R
}
extension RelabeledRef where Self: ~Copyable {}
extension RelabeledRefMut where Self: ~Copyable {}
extension RelabeledRef where Self: ~Copyable {
	@inlinable public func labeled() throws(CheckError) -> Ref<Labeled>
}
public struct Relabeled: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ label: Swift.String) -> Relabeled
}
public protocol BufferRef: ~Copyable {
	func _withBuffer<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Buffer_ref) throws -> R) throws -> R
}
public protocol BufferRefMut: BufferRef, ~Copyable {
	mutating func _withBufferMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Buffer_mut) throws -> R) throws -> R
}
extension Buffer: BufferRefMut {
	@inlinable public func _withBuffer<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Buffer_ref) throws -> R) throws -> R
	@inlinable public func _withBufferMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Buffer_mut) throws -> R) throws -> R
}
extension Ref: BufferRef where T == Buffer {
	@inlinable public func _withBuffer<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Buffer_ref) throws -> R) throws -> R
}
extension RefMut: BufferRef, BufferRefMut where T == Buffer {
	@inlinable public func _withBuffer<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Buffer_ref) throws -> R) throws -> R
	@inlinable public mutating func _withBufferMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Buffer_mut) throws -> R) throws -> R
}
extension BufferRef where Self: ~Copyable {}
extension BufferRefMut where Self: ~Copyable {}
extension BufferRefMut where Self: ~Copyable {
	@inlinable public mutating func blank() throws(CheckError)
}
extension BufferRef where Self: ~Copyable {
	@inlinable public func zeroed() throws(CheckError) -> Swift.Bool
}
public struct Buffer: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ len: Swift.UInt32) -> Buffer
}
public protocol LocalWaiterRef: ~Copyable {
	func _withLocalWaiter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LocalWaiter_ref) throws -> R) throws -> R
}
public protocol LocalWaiterRefMut: LocalWaiterRef, ~Copyable {
	mutating func _withLocalWaiterMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LocalWaiter_mut) throws -> R) throws -> R
}
extension LocalWaiter: LocalWaiterRefMut {
	@inlinable public func _withLocalWaiter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LocalWaiter_ref) throws -> R) throws -> R
	@inlinable public func _withLocalWaiterMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LocalWaiter_mut) throws -> R) throws -> R
}
extension Ref: LocalWaiterRef where T == LocalWaiter {
	@inlinable public func _withLocalWaiter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LocalWaiter_ref) throws -> R) throws -> R
}
extension RefMut: LocalWaiterRef, LocalWaiterRefMut where T == LocalWaiter {
	@inlinable public func _withLocalWaiter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LocalWaiter_ref) throws -> R) throws -> R
	@inlinable public mutating func _withLocalWaiterMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LocalWaiter_mut) throws -> R) throws -> R
}
extension LocalWaiterRef where Self: ~Copyable {}
extension LocalWaiterRefMut where Self: ~Copyable {}
public struct LocalWaiter: ~Copyable {
	@inlinable public static func new(_ waker: @escaping @Sendable () -> Void) -> LocalWaiter
	@inlinable nonisolated(nonsending) public static func pollReady(_ n: Swift.UInt32) async throws -> Swift.UInt32
}
public protocol RetryRef: ~Copyable {
	func _withRetry<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retry_ref) throws -> R) throws -> R
}
public protocol RetryRefMut: RetryRef, ~Copyable {
	mutating func _withRetryMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retry_mut) throws -> R) throws -> R
}
extension Retry: RetryRefMut {
	@inlinable public func _withRetry<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retry_ref) throws -> R) throws -> R
	@inlinable public func _withRetryMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retry_mut) throws -> R) throws -> R
}
extension Ref: RetryRef where T == Retry {
	@inlinable public func _withRetry<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retry_ref) throws -> R) throws -> R
}
extension RefMut: RetryRef, RetryRefMut where T == Retry {
	@inlinable public func _withRetry<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retry_ref) throws -> R) throws -> R
	@inlinable public mutating func _withRetryMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Retry_mut) throws -> R) throws -> R
}
extension RetryRef where Self: ~Copyable {}
extension RetryRefMut where Self: ~Copyable {}
extension RetryRef where Self: ~Copyable {
	@inlinable public var limitGet: Swift.UInt32? { get }
}
extension RetryRefMut where Self: ~Copyable {
	@inlinable public mutating func limitSet(_ value: Swift.UInt32?) throws(CheckError)
}
extension RetryRef where Self: ~Copyable {
	@inlinable public var delayGet: Swift.UInt32? { get }
}
extension RetryRefMut where Self: ~Copyable {
	@inlinable public mutating func delaySet(_ value: Swift.UInt32?) throws(CheckError)
}
extension RetryRef where Self: ~Copyable {
	@inlinable public func limit() throws(CheckError) -> Swift.UInt32
}
extension RetryRef where Self: ~Copyable {
	@inlinable public func delay() throws(CheckError) -> Swift.UInt32
}
extension RetryRefMut where Self: ~Copyable {
	@inlinable public mutating func setLimit(_ limit: Swift.UInt32) throws(CheckError)
}
public struct Retry: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ limit: Swift.UInt32?) -> Retry
}
public protocol DigestRef: ~Copyable {
	func _withDigest<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Digest_ref) throws -> R) throws -> R
}
public protocol DigestRefMut: DigestRef, ~Copyable {
	mutating func _withDigestMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Digest_mut) throws -> R) throws -> R
}
extension Digest: DigestRefMut {
	@inlinable public func _withDigest<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Digest_ref) throws -> R) throws -> R
	@inlinable public func _withDigestMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Digest_mut) throws -> R) throws -> R
}
extension Ref: DigestRef where T == Digest {
	@inlinable public func _withDigest<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Digest_ref) throws -> R) throws -> R
}
extension RefMut: DigestRef, DigestRefMut where T == Digest {
	@inlinable public func _withDigest<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Digest_ref) throws -> R) throws -> R
	@inlinable public mutating func _withDigestMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Digest_mut) throws -> R) throws -> R
}
extension DigestRef where Self: ~Copyable {}
extension DigestRefMut where Self: ~Copyable {}
extension DigestRef where Self: ~Copyable {
	@inlinable public var sumGet: ArrayU8x4 { get }
}
extension DigestRefMut where Self: ~Copyable {
	@inlinable public mutating func sumSet(_ value: ArrayU8x4) throws(CheckError)
}
extension DigestRef where Self: ~Copyable {
	@inlinable public func flipped(_ mask: ArrayU8x4) throws(CheckError) -> ArrayU8x4
}
public struct Digest: ~Copyable, @unchecked Sendable {
	@inlinable public static func new() -> Digest
}
public protocol CursorRef: ~Copyable {
	func _withCursor<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Cursor_ref) throws -> R) throws -> R
}
public protocol CursorRefMut: CursorRef, ~Copyable {
	mutating func _withCursorMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Cursor_mut) throws -> R) throws -> R
}
extension Cursor: CursorRefMut {
	@inlinable public func _withCursor<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Cursor_ref) throws -> R) throws -> R
	@inlinable public func _withCursorMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Cursor_mut) throws -> R) throws -> R
}
extension Ref: CursorRef where T == Cursor {
	@inlinable public func _withCursor<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Cursor_ref) throws -> R) throws -> R
}
extension RefMut: CursorRef, CursorRefMut where T == Cursor {
	@inlinable public func _withCursor<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Cursor_ref) throws -> R) throws -> R
	@inlinable public mutating func _withCursorMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Cursor_mut) throws -> R) throws -> R
}
extension CursorRef where Self: ~Copyable {}
extension CursorRefMut where Self: ~Copyable {}
extension CursorRef where Self: ~Copyable {
	@inlinable public func at() throws(CheckError) -> Swift.UInt64
}
public struct Cursor: ~Copyable, @unchecked Sendable {}
public protocol OuterInnerU8Ref: ~Copyable {
	func _withOuterInnerU8<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Outer_Inner_u8_ref) throws -> R) throws -> R
}
public protocol OuterInnerU8RefMut: OuterInnerU8Ref, ~Copyable {
	mutating func _withOuterInnerU8Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Outer_Inner_u8_mut) throws -> R) throws -> R
}
extension OuterInnerU8: OuterInnerU8RefMut {
	@inlinable public func _withOuterInnerU8<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Outer_Inner_u8_ref) throws -> R) throws -> R
	@inlinable public func _withOuterInnerU8Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Outer_Inner_u8_mut) throws -> R) throws -> R
}
extension Ref: OuterInnerU8Ref where T == OuterInnerU8 {
	@inlinable public func _withOuterInnerU8<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Outer_Inner_u8_ref) throws -> R) throws -> R
}
extension RefMut: OuterInnerU8Ref, OuterInnerU8RefMut where T == OuterInnerU8 {
	@inlinable public func _withOuterInnerU8<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Outer_Inner_u8_ref) throws -> R) throws -> R
	@inlinable public mutating func _withOuterInnerU8Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Outer_Inner_u8_mut) throws -> R) throws -> R
}
extension OuterInnerU8Ref where Self: ~Copyable {}
extension OuterInnerU8RefMut where Self: ~Copyable {}
extension OuterInnerU8Ref where Self: ~Copyable {
	@inlinable public func get() throws(CheckError) -> Swift.UInt8
}
public struct OuterInnerU8: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ value: Swift.UInt8) -> OuterInnerU8
}
public protocol SlotU32Ref: ~Copyable {
	func _withSlotU32<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u32_ref) throws -> R) throws -> R
}
public protocol SlotU32RefMut: SlotU32Ref, ~Copyable {
	mutating func _withSlotU32Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u32_mut) throws -> R) throws -> R
}
extension SlotU32: SlotU32RefMut {
	@inlinable public func _withSlotU32<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u32_ref) throws -> R) throws -> R
	@inlinable public func _withSlotU32Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u32_mut) throws -> R) throws -> R
}
extension Ref: SlotU32Ref where T == SlotU32 {
	@inlinable public func _withSlotU32<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u32_ref) throws -> R) throws -> R
}
extension RefMut: SlotU32Ref, SlotU32RefMut where T == SlotU32 {
	@inlinable public func _withSlotU32<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u32_ref) throws -> R) throws -> R
	@inlinable public mutating func _withSlotU32Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u32_mut) throws -> R) throws -> R
}
extension SlotU32Ref where Self: ~Copyable {}
extension SlotU32RefMut where Self: ~Copyable {}
extension SlotU32Ref where Self: ~Copyable {
	@inlinable public var valueGet: Swift.UInt32 { get }
}
extension SlotU32RefMut where Self: ~Copyable {
	@inlinable public mutating func valueSet(_ value: Swift.UInt32) throws(CheckError)
}
public struct SlotU32: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ value: Swift.UInt32) -> SlotU32
}
public protocol SlotU8Ref: ~Copyable {
	func _withSlotU8<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u8_ref) throws -> R) throws -> R
}
public protocol SlotU8RefMut: SlotU8Ref, ~Copyable {
	mutating func _withSlotU8Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u8_mut) throws -> R) throws -> R
}
extension SlotU8: SlotU8RefMut {
	@inlinable public func _withSlotU8<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u8_ref) throws -> R) throws -> R
	@inlinable public func _withSlotU8Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u8_mut) throws -> R) throws -> R
}
extension Ref: SlotU8Ref where T == SlotU8 {
	@inlinable public func _withSlotU8<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u8_ref) throws -> R) throws -> R
}
extension RefMut: SlotU8Ref, SlotU8RefMut where T == SlotU8 {
	@inlinable public func _withSlotU8<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u8_ref) throws -> R) throws -> R
	@inlinable public mutating func _withSlotU8Mut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Slot_u8_mut) throws -> R) throws -> R
}
extension SlotU8Ref where Self: ~Copyable {}
extension SlotU8RefMut where Self: ~Copyable {}
extension SlotU8Ref where Self: ~Copyable {
	@inlinable public var valueGet: Swift.UInt8 { get }
}
extension SlotU8RefMut where Self: ~Copyable {
	@inlinable public mutating func valueSet(_ value: Swift.UInt8) throws(CheckError)
}
extension SlotU8Ref where Self: ~Copyable {
	@inlinable public func value() throws(CheckError) -> Swift.UInt16
}
public struct SlotU8: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ value: Swift.UInt8) -> SlotU8
}
public protocol ResolvingRef: ~Copyable {
	func _withResolving<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Resolving_ref) throws -> R) throws -> R
}
public protocol ResolvingRefMut: ResolvingRef, ~Copyable {
	mutating func _withResolvingMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Resolving_mut) throws -> R) throws -> R
}
extension Resolving: ResolvingRefMut {
	@inlinable public func _withResolving<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Resolving_ref) throws -> R) throws -> R
	@inlinable public func _withResolvingMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Resolving_mut) throws -> R) throws -> R
}
extension Ref: ResolvingRef where T == Resolving {
	@inlinable public func _withResolving<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Resolving_ref) throws -> R) throws -> R
}
extension RefMut: ResolvingRef, ResolvingRefMut where T == Resolving {
	@inlinable public func _withResolving<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Resolving_ref) throws -> R) throws -> R
	@inlinable public mutating func _withResolvingMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Resolving_mut) throws -> R) throws -> R
}
extension ResolvingRef where Self: ~Copyable {}
extension ResolvingRefMut where Self: ~Copyable {}
extension ResolvingRef where Self: ~Copyable {
	@inlinable public func _0_get() throws(CheckError) -> TlsResolver
}
extension ResolvingRefMut where Self: ~Copyable {
	@inlinable public mutating func _0_set(_ value: consuming TlsResolver) throws(CheckError)
}
public struct Resolving: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Resolving
}
public protocol CodecsRef: ~Copyable {
	func _withCodecs<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Codecs_ref) throws -> R) throws -> R
}
public protocol CodecsRefMut: CodecsRef, ~Copyable {
	mutating func _withCodecsMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Codecs_mut) throws -> R) throws -> R
}
extension Codecs: CodecsRefMut {
	@inlinable public func _withCodecs<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Codecs_ref) throws -> R) throws -> R
	@inlinable public func _withCodecsMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Codecs_mut) throws -> R) throws -> R
}
extension Ref: CodecsRef where T == Codecs {
	@inlinable public func _withCodecs<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Codecs_ref) throws -> R) throws -> R
}
extension RefMut: CodecsRef, CodecsRefMut where T == Codecs {
	@inlinable public func _withCodecs<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Codecs_ref) throws -> R) throws -> R
	@inlinable public mutating func _withCodecsMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Codecs_mut) throws -> R) throws -> R
}
extension CodecsRef where Self: ~Copyable {}
extension CodecsRefMut where Self: ~Copyable {}
extension CodecsRef where Self: ~Copyable {
	@inlinable public func listGet() throws(CheckError) -> UniqueArray<TlsCodec>
}
extension CodecsRefMut where Self: ~Copyable {
	@inlinable public mutating func listSet(_ value: consuming UniqueArray<TlsCodec>) throws(CheckError)
}
extension CodecsRefMut where Self: ~Copyable {
	@inlinable public mutating func ids() throws(CheckError) -> Swift.UInt32
}
public struct Codecs: ~Copyable, @unchecked Sendable {
	@inlinable public static func `default`() -> Codecs
	@inlinable public static func new() -> Codecs
}
public protocol DerRef: ~Copyable {
	func _withDer<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Der_ref) throws -> R) throws -> R
}
public protocol DerRefMut: DerRef, ~Copyable {
	mutating func _withDerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Der_mut) throws -> R) throws -> R
}
extension Der: DerRefMut {
	@inlinable public func _withDer<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Der_ref) throws -> R) throws -> R
	@inlinable public func _withDerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Der_mut) throws -> R) throws -> R
}
extension Ref: DerRef where T == Der {
	@inlinable public func _withDer<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Der_ref) throws -> R) throws -> R
}
extension RefMut: DerRef, DerRefMut where T == Der {
	@inlinable public func _withDer<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Der_ref) throws -> R) throws -> R
	@inlinable public mutating func _withDerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Der_mut) throws -> R) throws -> R
}
extension DerRef where Self: ~Copyable {}
extension DerRefMut where Self: ~Copyable {}
extension DerRef where Self: ~Copyable {
	@inlinable public func shares(_ other: borrowing some DerRef & ~Copyable) throws(CheckError) -> Swift.Bool
}
extension DerRef where Self: ~Copyable {
	@inlinable public func bytes() throws(CheckError) -> Bytes
}
public struct Der: ~Copyable, @unchecked Sendable {
	@inlinable public static func fromSlice(_ bytes: borrowing StaticBytes) -> Der
}
public protocol VerbosityRef: ~Copyable {
	func _withVerbosity<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Verbosity_ref) throws -> R) throws -> R
}
public protocol VerbosityRefMut: VerbosityRef, ~Copyable {
	mutating func _withVerbosityMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Verbosity_mut) throws -> R) throws -> R
}
extension Verbosity: VerbosityRefMut {
	@inlinable public func _withVerbosity<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Verbosity_ref) throws -> R) throws -> R
	@inlinable public func _withVerbosityMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Verbosity_mut) throws -> R) throws -> R
}
extension Ref: VerbosityRef where T == Verbosity {
	@inlinable public func _withVerbosity<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Verbosity_ref) throws -> R) throws -> R
}
extension RefMut: VerbosityRef, VerbosityRefMut where T == Verbosity {
	@inlinable public func _withVerbosity<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Verbosity_ref) throws -> R) throws -> R
	@inlinable public mutating func _withVerbosityMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Verbosity_mut) throws -> R) throws -> R
}
extension VerbosityRef where Self: ~Copyable {}
extension VerbosityRefMut where Self: ~Copyable {}
extension VerbosityRef where Self: ~Copyable {
	@inlinable public var levelGet: Level { get }
}
extension VerbosityRefMut where Self: ~Copyable {
	@inlinable public mutating func levelSet(_ value: Level) throws(CheckError)
}
extension VerbosityRef where Self: ~Copyable {
	@inlinable public func filter() throws(CheckError) -> Level?
}
public struct Verbosity: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ level: Level) -> Verbosity
}
public protocol SiteRef: ~Copyable {
	func _withSite<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Site_ref) throws -> R) throws -> R
}
public protocol SiteRefMut: SiteRef, ~Copyable {
	mutating func _withSiteMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Site_mut) throws -> R) throws -> R
}
extension Site: SiteRefMut {
	@inlinable public func _withSite<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Site_ref) throws -> R) throws -> R
	@inlinable public func _withSiteMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Site_mut) throws -> R) throws -> R
}
extension Ref: SiteRef where T == Site {
	@inlinable public func _withSite<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Site_ref) throws -> R) throws -> R
}
extension RefMut: SiteRef, SiteRefMut where T == Site {
	@inlinable public func _withSite<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Site_ref) throws -> R) throws -> R
	@inlinable public mutating func _withSiteMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Site_mut) throws -> R) throws -> R
}
extension SiteRef where Self: ~Copyable {}
extension SiteRefMut where Self: ~Copyable {}
extension SiteRef where Self: ~Copyable {
	@inlinable public func homeGet() throws(CheckError) -> Ref<Url>
}
extension SiteRefMut where Self: ~Copyable {
	@inlinable public mutating func homeSet(_ value: consuming Url) throws(CheckError)
}
public struct Site: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ home: consuming Url) throws(CheckError) -> Site
}
public protocol TrailRef: ~Copyable {
	func _withTrail<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Trail_ref) throws -> R) throws -> R
}
public protocol TrailRefMut: TrailRef, ~Copyable {
	mutating func _withTrailMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Trail_mut) throws -> R) throws -> R
}
extension Trail: TrailRefMut {
	@inlinable public func _withTrail<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Trail_ref) throws -> R) throws -> R
	@inlinable public func _withTrailMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Trail_mut) throws -> R) throws -> R
}
extension Ref: TrailRef where T == Trail {
	@inlinable public func _withTrail<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Trail_ref) throws -> R) throws -> R
}
extension RefMut: TrailRef, TrailRefMut where T == Trail {
	@inlinable public func _withTrail<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Trail_ref) throws -> R) throws -> R
	@inlinable public mutating func _withTrailMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Trail_mut) throws -> R) throws -> R
}
extension TrailRef where Self: ~Copyable {}
extension TrailRefMut where Self: ~Copyable {}
extension TrailRef where Self: ~Copyable {
	@inlinable public func points() throws(CheckError) -> Ref<RustValue_api_slice_Point>
}
extension TrailRef where Self: ~Copyable {
	@inlinable public func labels() throws(CheckError) -> Ref<RustValue_api_slice_Label>
}
extension TrailRef where Self: ~Copyable {
	@inlinable public func iter() throws(CheckError) -> [Point]
}
extension TrailRef where Self: ~Copyable {
	@inlinable public func names() throws(CheckError) -> [Swift.String]
}
extension TrailRef where Self: ~Copyable {
	@inlinable public func beyond(_ x: Swift.Int32) throws(CheckError) -> [Point]
}
extension TrailRef where Self: ~Copyable {
	@inlinable public func bytes() throws(CheckError) -> Bytes
}
extension TrailRefMut where Self: ~Copyable {
	@inlinable public mutating func drain() throws(CheckError) -> [Label]
}
public struct Trail: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ points: borrowing some View_api_slice_Point_arg & ~Copyable & ~Escapable, _ names: borrowing some View_api_slice_string_arg & ~Copyable & ~Escapable) throws(CheckError) -> Trail
}
public protocol WorkerRef: ~Copyable {
	func _withWorker<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Worker_ref) throws -> R) throws -> R
}
public protocol WorkerRefMut: WorkerRef, ~Copyable {
	mutating func _withWorkerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Worker_mut) throws -> R) throws -> R
}
extension Worker: WorkerRefMut {
	@inlinable public func _withWorker<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Worker_ref) throws -> R) throws -> R
	@inlinable public func _withWorkerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Worker_mut) throws -> R) throws -> R
}
extension Ref: WorkerRef where T == Worker {
	@inlinable public func _withWorker<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Worker_ref) throws -> R) throws -> R
}
extension RefMut: WorkerRef, WorkerRefMut where T == Worker {
	@inlinable public func _withWorker<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Worker_ref) throws -> R) throws -> R
	@inlinable public mutating func _withWorkerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Worker_mut) throws -> R) throws -> R
}
extension WorkerRef where Self: ~Copyable {}
extension WorkerRefMut where Self: ~Copyable {}
extension WorkerRef where Self: ~Copyable {
	@inlinable public func id() throws(CheckError) -> Swift.UInt32
}
public struct Worker: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ id: Swift.UInt32) throws(CheckError) -> Worker
}
public protocol HandleRef: ~Copyable {
	func _withHandle<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Handle_ref) throws -> R) throws -> R
}
public protocol HandleRefMut: HandleRef, ~Copyable {
	mutating func _withHandleMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Handle_mut) throws -> R) throws -> R
}
extension Handle: HandleRefMut {
	@inlinable public func _withHandle<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Handle_ref) throws -> R) throws -> R
	@inlinable public func _withHandleMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Handle_mut) throws -> R) throws -> R
}
extension Ref: HandleRef where T == Handle {
	@inlinable public func _withHandle<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Handle_ref) throws -> R) throws -> R
}
extension RefMut: HandleRef, HandleRefMut where T == Handle {
	@inlinable public func _withHandle<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Handle_ref) throws -> R) throws -> R
	@inlinable public mutating func _withHandleMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Handle_mut) throws -> R) throws -> R
}
extension HandleRef where Self: ~Copyable {}
extension HandleRefMut where Self: ~Copyable {}
extension HandleRef where Self: ~Copyable {
	@inlinable public func count() throws(CheckError) -> Swift.UInt32
}
public struct Handle: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ count: Swift.UInt32) -> Handle
	@inlinable nonisolated(nonsending) public static func later(_ count: Swift.UInt32) async throws -> Handle
}
public protocol HolderRef: ~Copyable {
	func _withHolder<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Holder_ref) throws -> R) throws -> R
}
public protocol HolderRefMut: HolderRef, ~Copyable {
	mutating func _withHolderMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Holder_mut) throws -> R) throws -> R
}
extension Holder: HolderRefMut {
	@inlinable public func _withHolder<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Holder_ref) throws -> R) throws -> R
	@inlinable public func _withHolderMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Holder_mut) throws -> R) throws -> R
}
extension Ref: HolderRef where T == Holder {
	@inlinable public func _withHolder<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Holder_ref) throws -> R) throws -> R
}
extension RefMut: HolderRef, HolderRefMut where T == Holder {
	@inlinable public func _withHolder<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Holder_ref) throws -> R) throws -> R
	@inlinable public mutating func _withHolderMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Holder_mut) throws -> R) throws -> R
}
extension HolderRef where Self: ~Copyable {}
extension HolderRefMut where Self: ~Copyable {}
extension HolderRef where Self: ~Copyable {
	@available(*, deprecated, message: "use `Dial`, whose 'level' is \"the same\" at $0\nand past it") @inlinable public var levelGet: Swift.UInt64 { get }
}
extension HolderRef where Self: ~Copyable {
	@available(*, deprecated, message: "use `Dial`, whose 'level' is \"the same\" at $0\nand past it") @inlinable public func doubled() throws(CheckError) -> Swift.UInt64
}
public struct Holder: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ level: Swift.UInt64) -> Holder
}
public protocol TagRef: ~Copyable {
	func _withTag<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tag_ref) throws -> R) throws -> R
}
public protocol TagRefMut: TagRef, ~Copyable {
	mutating func _withTagMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tag_mut) throws -> R) throws -> R
}
extension Tag: TagRefMut {
	@inlinable public func _withTag<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tag_ref) throws -> R) throws -> R
	@inlinable public func _withTagMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tag_mut) throws -> R) throws -> R
}
extension Ref: TagRef where T == Tag {
	@inlinable public func _withTag<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tag_ref) throws -> R) throws -> R
}
extension RefMut: TagRef, TagRefMut where T == Tag {
	@inlinable public func _withTag<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tag_ref) throws -> R) throws -> R
	@inlinable public mutating func _withTagMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tag_mut) throws -> R) throws -> R
}
extension TagRef where Self: ~Copyable {}
extension TagRefMut where Self: ~Copyable {}
extension TagRefMut where Self: ~Copyable {
	@inlinable public mutating func tagged(_ n: inout RefMut<Swift.UInt32>, _ f: @Sendable () -> Swift.Unicode.Scalar) throws(CheckError) -> Ref<RustStr>
}
public struct Tag: ~Copyable, @unchecked Sendable {
	@inlinable public static func `default`() -> Tag
	@inlinable public static func new() -> Tag
}
public protocol ShelfRef: ~Copyable {
	func _withShelf<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Shelf_ref) throws -> R) throws -> R
}
public protocol ShelfRefMut: ShelfRef, ~Copyable {
	mutating func _withShelfMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Shelf_mut) throws -> R) throws -> R
}
extension Shelf: ShelfRefMut {
	@inlinable public func _withShelf<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Shelf_ref) throws -> R) throws -> R
	@inlinable public func _withShelfMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Shelf_mut) throws -> R) throws -> R
}
extension Ref: ShelfRef where T == Shelf {
	@inlinable public func _withShelf<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Shelf_ref) throws -> R) throws -> R
}
extension RefMut: ShelfRef, ShelfRefMut where T == Shelf {
	@inlinable public func _withShelf<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Shelf_ref) throws -> R) throws -> R
	@inlinable public mutating func _withShelfMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Shelf_mut) throws -> R) throws -> R
}
extension ShelfRef where Self: ~Copyable {}
extension ShelfRefMut where Self: ~Copyable {}
extension ShelfRef where Self: ~Copyable {
	@inlinable public var genreGet: Ref<RustStr> { get }
}
extension ShelfRefMut where Self: ~Copyable {
	@inlinable public mutating func add(_ book: Book) throws(CheckError)
}
extension ShelfRef where Self: ~Copyable {
	@inlinable public func book(_ at: Swift.UInt32) throws(CheckError) -> Ref<Book>
}
extension ShelfRefMut where Self: ~Copyable {
	@inlinable public mutating func bookMut(_ at: Swift.UInt32) throws(CheckError) -> RefMut<Book>
}
extension ShelfRef where Self: ~Copyable {
	@inlinable public func label() throws(CheckError) -> Ref<RustStr>
}
extension ShelfRef where Self: ~Copyable {
	@inlinable public func find(_ title: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Ref<Book>?
}
extension ShelfRef where Self: ~Copyable {
	@inlinable public func firstTitle() throws(CheckError) -> Ref<RustStr>?
}
extension ShelfRef where Self: ~Copyable {
	@inlinable public func tuck(_ first: consuming Leaf, _ second: consuming Leaf) throws(CheckError) -> Ref<RustStr>
}
extension ShelfRef where Self: ~Copyable {
	@inlinable public func titled(_ title: borrowing Ref<RustStr>) throws(CheckError) -> Ref<Book>
}
public struct Shelf: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ label: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Shelf
}
public protocol ScratchRef: ~Copyable {
	func _withScratch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Scratch_ref) throws -> R) throws -> R
}
public protocol ScratchRefMut: ScratchRef, ~Copyable {
	mutating func _withScratchMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Scratch_mut) throws -> R) throws -> R
}
extension Scratch: ScratchRefMut {
	@inlinable public func _withScratch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Scratch_ref) throws -> R) throws -> R
	@inlinable public func _withScratchMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Scratch_mut) throws -> R) throws -> R
}
extension Ref: ScratchRef where T == Scratch {
	@inlinable public func _withScratch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Scratch_ref) throws -> R) throws -> R
}
extension RefMut: ScratchRef, ScratchRefMut where T == Scratch {
	@inlinable public func _withScratch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Scratch_ref) throws -> R) throws -> R
	@inlinable public mutating func _withScratchMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Scratch_mut) throws -> R) throws -> R
}
extension ScratchRef where Self: ~Copyable {}
extension ScratchRefMut where Self: ~Copyable {}
extension ScratchRefMut where Self: ~Copyable {
	@inlinable public mutating func bytesMut() throws(CheckError) -> RefMut<RustSliceU8>
}
extension ScratchRefMut where Self: ~Copyable {
	@inlinable public mutating func textMut() throws(CheckError) -> RefMut<RustStr>
}
extension ScratchRefMut where Self: ~Copyable {
	@inlinable public mutating func partsMut() throws(CheckError) -> (RefMut<RustSliceU8>?, RefMut<RustStr>?)
}
extension ScratchRefMut where Self: ~Copyable {
	@inlinable public mutating func bytesPast(_ mark: borrowing Ref<RustStr>) throws(CheckError) -> RefMut<RustSliceU8>
}
extension ScratchRefMut where Self: ~Copyable {
	@inlinable public mutating func textPast(_ mark: borrowing Ref<RustStr>) throws(CheckError) -> RefMut<RustStr>?
}
public struct Scratch: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ text: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Scratch
}
public protocol LeafRef: ~Copyable {
	func _withLeaf<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Leaf_ref) throws -> R) throws -> R
}
public protocol LeafRefMut: LeafRef, ~Copyable {
	mutating func _withLeafMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Leaf_mut) throws -> R) throws -> R
}
extension Leaf: LeafRefMut {
	@inlinable public func _withLeaf<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Leaf_ref) throws -> R) throws -> R
	@inlinable public func _withLeafMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Leaf_mut) throws -> R) throws -> R
}
extension Ref: LeafRef where T == Leaf {
	@inlinable public func _withLeaf<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Leaf_ref) throws -> R) throws -> R
}
extension RefMut: LeafRef, LeafRefMut where T == Leaf {
	@inlinable public func _withLeaf<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Leaf_ref) throws -> R) throws -> R
	@inlinable public mutating func _withLeafMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Leaf_mut) throws -> R) throws -> R
}
extension LeafRef where Self: ~Copyable {}
extension LeafRefMut where Self: ~Copyable {}
public struct Leaf: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Leaf
}
public protocol SatchelRef: ~Copyable {
	func _withSatchel<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Satchel_ref) throws -> R) throws -> R
}
public protocol SatchelRefMut: SatchelRef, ~Copyable {
	mutating func _withSatchelMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Satchel_mut) throws -> R) throws -> R
}
extension Satchel: SatchelRefMut {
	@inlinable public func _withSatchel<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Satchel_ref) throws -> R) throws -> R
	@inlinable public func _withSatchelMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Satchel_mut) throws -> R) throws -> R
}
extension Ref: SatchelRef where T == Satchel {
	@inlinable public func _withSatchel<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Satchel_ref) throws -> R) throws -> R
}
extension RefMut: SatchelRef, SatchelRefMut where T == Satchel {
	@inlinable public func _withSatchel<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Satchel_ref) throws -> R) throws -> R
	@inlinable public mutating func _withSatchelMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Satchel_mut) throws -> R) throws -> R
}
extension SatchelRef where Self: ~Copyable {}
extension SatchelRefMut where Self: ~Copyable {}
extension SatchelRef where Self: ~Copyable {
	@inlinable public var bookGet: Book { get }
}
extension SatchelRefMut where Self: ~Copyable {
	@inlinable public mutating func bookSet(_ value: Book) throws(CheckError)
}
extension SatchelRef where Self: ~Copyable {
	@inlinable public func seed() throws(CheckError) -> Swift.UInt8
}
public struct Satchel: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ book: Book) throws(CheckError) -> Satchel
}
public protocol KeyIndexRef: ~Copyable {
	func _withKeyIndex<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyIndex_ref) throws -> R) throws -> R
}
public protocol KeyIndexRefMut: KeyIndexRef, ~Copyable {
	mutating func _withKeyIndexMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyIndex_mut) throws -> R) throws -> R
}
extension KeyIndex: KeyIndexRefMut {
	@inlinable public func _withKeyIndex<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyIndex_ref) throws -> R) throws -> R
	@inlinable public func _withKeyIndexMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyIndex_mut) throws -> R) throws -> R
}
extension Ref: KeyIndexRef where T == KeyIndex {
	@inlinable public func _withKeyIndex<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyIndex_ref) throws -> R) throws -> R
}
extension RefMut: KeyIndexRef, KeyIndexRefMut where T == KeyIndex {
	@inlinable public func _withKeyIndex<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyIndex_ref) throws -> R) throws -> R
	@inlinable public mutating func _withKeyIndexMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyIndex_mut) throws -> R) throws -> R
}
extension KeyIndexRef where Self: ~Copyable {}
extension KeyIndexRefMut where Self: ~Copyable {}
extension KeyIndexRef where Self: ~Copyable {
	@inlinable public func contains(_ key: borrowing some KeyRef & ~Copyable) throws(CheckError) -> Swift.Bool
}
public struct KeyIndex: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ keys: consuming UniqueArray<Key>) throws(CheckError) -> KeyIndex
}
public protocol AreaRef: ~Copyable {
	func _withArea<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Area_ref) throws -> R) throws -> R
}
public protocol AreaRefMut: AreaRef, ~Copyable {
	mutating func _withAreaMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Area_mut) throws -> R) throws -> R
}
extension Area: AreaRefMut {
	@inlinable public func _withArea<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Area_ref) throws -> R) throws -> R
	@inlinable public func _withAreaMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Area_mut) throws -> R) throws -> R
}
extension Ref: AreaRef where T == Area {
	@inlinable public func _withArea<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Area_ref) throws -> R) throws -> R
}
extension RefMut: AreaRef, AreaRefMut where T == Area {
	@inlinable public func _withArea<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Area_ref) throws -> R) throws -> R
	@inlinable public mutating func _withAreaMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Area_mut) throws -> R) throws -> R
}
extension AreaRef where Self: ~Copyable {}
extension AreaRefMut where Self: ~Copyable {}
extension Ref where T == Area {
	@inlinable public var debugDescription: Swift.String { get }
}
extension Ref where T == Area {
	@inlinable public func clone() throws(CheckError) -> Area
}
extension AreaRef where Self: ~Copyable {
	@inlinable public func size() throws(CheckError) -> Size
}
extension AreaRef where Self: ~Copyable {
	@inlinable public func pixels() throws(CheckError) -> Swift.UInt64
}
extension AreaRef where Self: ~Copyable {
	@inlinable public func scaledPoint(_ by: Point) throws(CheckError) -> Swift.UInt64
}
public struct Area: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Area
	@inlinable public static func new(_ size: Size) -> Area
}
public protocol CounterRef: ~Copyable {
	func _withCounter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Counter_ref) throws -> R) throws -> R
}
public protocol CounterRefMut: CounterRef, ~Copyable {
	mutating func _withCounterMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Counter_mut) throws -> R) throws -> R
}
extension Counter: CounterRefMut {
	@inlinable public func _withCounter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Counter_ref) throws -> R) throws -> R
	@inlinable public func _withCounterMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Counter_mut) throws -> R) throws -> R
}
extension Ref: CounterRef where T == Counter {
	@inlinable public func _withCounter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Counter_ref) throws -> R) throws -> R
}
extension RefMut: CounterRef, CounterRefMut where T == Counter {
	@inlinable public func _withCounter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Counter_ref) throws -> R) throws -> R
	@inlinable public mutating func _withCounterMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Counter_mut) throws -> R) throws -> R
}
extension CounterRef where Self: ~Copyable {}
extension CounterRefMut where Self: ~Copyable {}
extension Ref where T == Counter {
	@inlinable public var debugDescription: Swift.String { get }
}
extension Ref where T == Counter {
	@inlinable public func clone() throws(CheckError) -> Counter
}
extension CounterRef where Self: ~Copyable {
	@inlinable public func get() throws(CheckError) -> Swift.UInt64
}
extension CounterRef where Self: ~Copyable {
	@inlinable public func offset(_ handle: Swift.UInt64, _ h: Swift.UInt64) throws(CheckError) -> Swift.UInt64
}
extension CounterRef where Self: ~Copyable {
	@inlinable public func name() throws(CheckError) -> Ref<RustStr>
}
extension CounterRefMut where Self: ~Copyable {
	@inlinable public mutating func add(_ n: Swift.UInt64) throws(CallError<Error>) -> Swift.UInt64
}
extension CounterRefMut where Self: ~Copyable {
	@inlinable public mutating func sub(_ n: Swift.UInt64) throws(CallError<Error>) -> Swift.UInt64
}
extension CounterRef where Self: ~Copyable {
	@inlinable public func edited() throws(CheckError) -> Swift.Bool
}
extension CounterRef where Self: ~Copyable {
	@inlinable public func plus() throws(CheckError) -> Swift.UInt64
}
extension CounterRef where Self: ~Copyable {
	@inlinable public func plus(other: borrowing Counter) throws(CheckError) -> Swift.UInt64
}
extension CounterRef where Self: ~Copyable {
	@inlinable public func clamped() throws(CheckError) -> Swift.UInt64
}
extension CounterRef where Self: ~Copyable {
	@inlinable public func clamped(low: borrowing Counter) throws(CheckError) -> Swift.UInt64
}
extension CounterRef where Self: ~Copyable {
	@inlinable public func clamped(high: borrowing Counter) throws(CheckError) -> Swift.UInt64
}
extension CounterRef where Self: ~Copyable {
	@inlinable public func clamped(low: borrowing Counter, high: borrowing Counter) throws(CheckError) -> Swift.UInt64
}
extension CounterRef where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public func plusLater() async throws -> Swift.UInt64
}
extension CounterRef where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public func plusLater(other: borrowing Counter) async throws -> Swift.UInt64
}
extension CounterRef where Self: ~Copyable {
	@inlinable public func addTo(_ other: inout Counter?) throws(CheckError) -> Swift.Bool
}
extension CounterRefMut where Self: ~Copyable {
	@inlinable public mutating func rename(_ name: Swift.String) throws(CheckError)
}
extension CounterRef where Self: ~Copyable {
	@inlinable public func `is`(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.Bool
}
public struct Counter: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Counter
	@inlinable public static func `default`() -> Counter
	@inlinable public static func new(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable, _ start: Swift.UInt64) throws(CheckError) -> Counter
	@inlinable public consuming func intoSum(_ close: Swift.UInt64) throws(CheckError) -> Swift.UInt64
	@inlinable public consuming func intoLabel(_ at: Point?) throws(CheckError) -> Label
	@inlinable public consuming func split(_ at: Swift.UInt64) throws(CheckError) -> Tuple2<Counter, Counter>
	@inlinable public consuming func halves() throws(CheckError) -> Tuple2<Counter, FixedArray2<Swift.UInt32>>
	@inlinable public consuming func halvesListed() throws(CheckError) -> Tuple2<Counter, [Swift.UInt32]>
	@inlinable public static func seededPoint(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable, _ from: Point) throws(CheckError) -> Counter
	@inlinable public static func seededCounter(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable, _ from: borrowing some CounterRef & ~Copyable) throws(CheckError) -> Counter
	@inlinable public static func seededSize(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable, _ from: Size) throws(CheckError) -> Counter
	@inlinable public static func seededWrapU32(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable, _ from: WrapU32) throws(CheckError) -> Counter
	@inlinable public static func seededPolarPoint(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable, _ from: PolarPoint) throws(CheckError) -> Counter
}
public protocol MeterRef: ~Copyable {
	func _withMeter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meter_ref) throws -> R) throws -> R
}
public protocol MeterRefMut: MeterRef, ~Copyable {
	mutating func _withMeterMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meter_mut) throws -> R) throws -> R
}
extension Meter: MeterRefMut {
	@inlinable public func _withMeter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meter_ref) throws -> R) throws -> R
	@inlinable public func _withMeterMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meter_mut) throws -> R) throws -> R
}
extension Ref: MeterRef where T == Meter {
	@inlinable public func _withMeter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meter_ref) throws -> R) throws -> R
}
extension RefMut: MeterRef, MeterRefMut where T == Meter {
	@inlinable public func _withMeter<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meter_ref) throws -> R) throws -> R
	@inlinable public mutating func _withMeterMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meter_mut) throws -> R) throws -> R
}
extension MeterRef where Self: ~Copyable {}
extension MeterRefMut where Self: ~Copyable {}
extension MeterRef where Self: ~Copyable {
	@inlinable public func add(_ n: Swift.UInt64) throws(CheckError) -> Swift.UInt64
}
extension MeterRef where Self: ~Copyable {
	@inlinable public func count() throws(CheckError) -> Swift.UInt64
}
extension MeterRef where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public func sumLater(_ other: borrowing some MeterRef & ~Copyable) async throws -> Swift.UInt64
}
extension MeterRefMut where Self: ~Copyable {
	@inlinable public mutating func reset() throws(CheckError)
}
public struct Meter: ~Copyable, @unchecked Sendable {
	@inlinable public static func `default`() -> Meter
}
public protocol MetersRef: ~Copyable {
	func _withMeters<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meters_ref) throws -> R) throws -> R
}
public protocol MetersRefMut: MetersRef, ~Copyable {
	mutating func _withMetersMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meters_mut) throws -> R) throws -> R
}
extension Meters: MetersRefMut {
	@inlinable public func _withMeters<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meters_ref) throws -> R) throws -> R
	@inlinable public func _withMetersMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meters_mut) throws -> R) throws -> R
}
extension Ref: MetersRef where T == Meters {
	@inlinable public func _withMeters<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meters_ref) throws -> R) throws -> R
}
extension RefMut: MetersRef, MetersRefMut where T == Meters {
	@inlinable public func _withMeters<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meters_ref) throws -> R) throws -> R
	@inlinable public mutating func _withMetersMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Meters_mut) throws -> R) throws -> R
}
extension MetersRef where Self: ~Copyable {}
extension MetersRefMut where Self: ~Copyable {}
extension MetersRef where Self: ~Copyable {
	@inlinable public func lastGet() throws(CheckError) -> Ref<Meter>
}
extension MetersRefMut where Self: ~Copyable {
	@inlinable public mutating func lastSet(_ value: consuming Meter) throws(CheckError)
}
extension MetersRef where Self: ~Copyable {
	@inlinable public func spareGet() throws(CheckError) -> Ref<Meter>?
}
extension MetersRefMut where Self: ~Copyable {
	@inlinable public mutating func spareSet(_ value: consuming Meter?) throws(CheckError)
}
extension MetersRef where Self: ~Copyable {
	@inlinable public func first() throws(CheckError) -> Ref<Meter>
}
extension MetersRefMut where Self: ~Copyable {
	@inlinable public mutating func clear() throws(CheckError)
}
public struct Meters: ~Copyable, @unchecked Sendable {
	@inlinable public static func `default`() -> Meters
	@inlinable public static func new() -> Meters
}
public protocol RegistryRef: ~Copyable {
	func _withRegistry<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Registry_ref) throws -> R) throws -> R
}
public protocol RegistryRefMut: RegistryRef, ~Copyable {
	mutating func _withRegistryMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Registry_mut) throws -> R) throws -> R
}
extension Registry: RegistryRefMut {
	@inlinable public func _withRegistry<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Registry_ref) throws -> R) throws -> R
	@inlinable public func _withRegistryMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Registry_mut) throws -> R) throws -> R
}
extension Ref: RegistryRef where T == Registry {
	@inlinable public func _withRegistry<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Registry_ref) throws -> R) throws -> R
}
extension RefMut: RegistryRef, RegistryRefMut where T == Registry {
	@inlinable public func _withRegistry<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Registry_ref) throws -> R) throws -> R
	@inlinable public mutating func _withRegistryMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Registry_mut) throws -> R) throws -> R
}
extension RegistryRef where Self: ~Copyable {}
extension RegistryRefMut where Self: ~Copyable {}
extension RegistryRef where Self: ~Copyable {
	@inlinable public func firstGet() throws(CheckError) -> Ref<Counter>
}
extension RegistryRefMut where Self: ~Copyable {
	@inlinable public mutating func firstSet(_ value: consuming Counter) throws(CheckError)
}
extension RegistryRef where Self: ~Copyable {
	@inlinable public func last() throws(CheckError) -> Ref<Counter>?
}
extension RegistryRefMut where Self: ~Copyable {
	@inlinable public mutating func push(_ counter: consuming Counter) throws(CheckError)
}
extension RegistryRefMut where Self: ~Copyable {
	@inlinable public mutating func edit(_ edit: @Sendable (inout Counter) -> Swift.Bool) throws(CheckError) -> Swift.Bool
}
public struct Registry: ~Copyable, @unchecked Sendable {
	@inlinable public static func `default`() -> Registry
	@inlinable public static func new(_ first: consuming Counter) throws(CheckError) -> Registry
}
public protocol LedgerRef: ~Copyable {
	func _withLedger<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Ledger_ref) throws -> R) throws -> R
}
public protocol LedgerRefMut: LedgerRef, ~Copyable {
	mutating func _withLedgerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Ledger_mut) throws -> R) throws -> R
}
extension Ledger: LedgerRefMut {
	@inlinable public func _withLedger<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Ledger_ref) throws -> R) throws -> R
	@inlinable public func _withLedgerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Ledger_mut) throws -> R) throws -> R
}
extension Ref: LedgerRef where T == Ledger {
	@inlinable public func _withLedger<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Ledger_ref) throws -> R) throws -> R
}
extension RefMut: LedgerRef, LedgerRefMut where T == Ledger {
	@inlinable public func _withLedger<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Ledger_ref) throws -> R) throws -> R
	@inlinable public mutating func _withLedgerMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Ledger_mut) throws -> R) throws -> R
}
extension LedgerRef where Self: ~Copyable {}
extension LedgerRefMut where Self: ~Copyable {}
extension LedgerRef where Self: ~Copyable {
	@inlinable public func published() throws(CheckError) -> Swift.UInt32
}
extension LedgerRef where Self: ~Copyable {
	@inlinable public func title() throws(CheckError) -> Swift.String
}
extension LedgerRefMut where Self: ~Copyable {
	@inlinable public mutating func seal() throws(CheckError)
}
public struct Ledger: ~Copyable, @unchecked Sendable {
	@inlinable public static func `default`() -> Ledger
	@inlinable public static func new() -> Ledger
	@inlinable public mutating func edit() throws(CallError<Error>) -> Draft
	@inlinable public mutating func receipt() throws(CheckError) -> Receipt
	@inlinable public mutating func noted() throws(CheckError) -> Receipt
	@inlinable public mutating func fileReceipt(_ item: consuming Receipt) throws(CheckError) -> FiledReceipt
	@inlinable public mutating func tab() throws(CheckError) -> Tab
	@inlinable public mutating func slip() throws(CheckError) -> Slip
}
public struct Slip: ~Copyable {
	@inlinable public func clone() throws(CheckError) -> Slip
	@inlinable public func receiptGet() throws(CheckError) -> Receipt
	@inlinable public mutating func receiptSet(_ value: consuming Receipt) throws(CheckError)
	@inlinable public func globalGet() throws(CheckError) -> Receipt
	@inlinable public mutating func globalSet(_ value: consuming Receipt) throws(CheckError)
	@inlinable public func count() throws(CheckError) -> Swift.UInt32
}
public protocol SheetRef: ~Copyable {
	func _withSheet<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Sheet_ref) throws -> R) throws -> R
}
public protocol SheetRefMut: SheetRef, ~Copyable {
	mutating func _withSheetMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Sheet_mut) throws -> R) throws -> R
}
extension Sheet: SheetRefMut {
	@inlinable public func _withSheet<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Sheet_ref) throws -> R) throws -> R
	@inlinable public func _withSheetMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Sheet_mut) throws -> R) throws -> R
}
extension Ref: SheetRef where T == Sheet {
	@inlinable public func _withSheet<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Sheet_ref) throws -> R) throws -> R
}
extension RefMut: SheetRef, SheetRefMut where T == Sheet {
	@inlinable public func _withSheet<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Sheet_ref) throws -> R) throws -> R
	@inlinable public mutating func _withSheetMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Sheet_mut) throws -> R) throws -> R
}
extension SheetRef where Self: ~Copyable {}
extension SheetRefMut where Self: ~Copyable {}
extension Ref where T == Sheet {
	@inlinable public var debugDescription: Swift.String { get }
}
extension Ref where T == Sheet {
	@inlinable public func clone() throws(CheckError) -> Sheet
}
extension SheetRef where Self: ~Copyable {
	@inlinable public var titleGet: Ref<RustValue_api_string> { get }
}
extension SheetRefMut where Self: ~Copyable {
	@inlinable public mutating func titleSet(_ value: Swift.String) throws(CheckError)
}
extension SheetRef where Self: ~Copyable {
	@inlinable public func lines() throws(CheckError) -> Swift.UInt32
}
extension SheetRefMut where Self: ~Copyable {
	@inlinable public mutating func write(_ line: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError)
}
extension SheetRef where Self: ~Copyable {
	@inlinable public func describe() throws(CheckError) -> Swift.String
}
public struct Sheet: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Sheet
	@inlinable public static func `default`() -> Sheet
	@inlinable public static func new() -> Sheet
}
public protocol NameRef: ~Copyable {
	func _withName<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Name_ref) throws -> R) throws -> R
}
public protocol NameRefMut: NameRef, ~Copyable {
	mutating func _withNameMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Name_mut) throws -> R) throws -> R
}
extension Name: NameRefMut {
	@inlinable public func _withName<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Name_ref) throws -> R) throws -> R
	@inlinable public func _withNameMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Name_mut) throws -> R) throws -> R
}
extension Ref: NameRef where T == Name {
	@inlinable public func _withName<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Name_ref) throws -> R) throws -> R
}
extension RefMut: NameRef, NameRefMut where T == Name {
	@inlinable public func _withName<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Name_ref) throws -> R) throws -> R
	@inlinable public mutating func _withNameMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Name_mut) throws -> R) throws -> R
}
extension NameRef where Self: ~Copyable {}
extension NameRefMut where Self: ~Copyable {}
extension Ref where T == Name {
	@inlinable public var debugDescription: Swift.String { get }
}
extension Ref where T == Name {
	@inlinable public func clone() throws(CheckError) -> Name
}
extension NameRef where Self: ~Copyable {
	@inlinable public func asStr() throws(CheckError) -> Ref<RustStr>
}
extension NameRef where Self: ~Copyable {
	@inlinable public func join(_ other: borrowing some NameRef & ~Copyable) throws(CheckError) -> Name
}
extension NameRef where Self: ~Copyable {
	@inlinable public func shares(_ other: borrowing some NameRef & ~Copyable) throws(CheckError) -> Swift.Bool
}
extension NameRefMut where Self: ~Copyable {
	@inlinable public mutating func rename(_ text: Swift.String) throws(CheckError)
}
public struct Name: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Name
	@inlinable public static func == (a: borrowing Name, b: borrowing Name) -> Swift.Bool
	@inlinable public static func owned(_ text: Swift.String) -> Name
	@inlinable public static func borrowed(_ text: StaticStr) -> Name
}
#if compiler(>=6.4)
extension Name: Equatable {}
#endif
public protocol ChannelRef: ~Copyable {
	func _withChannel<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Channel_ref) throws -> R) throws -> R
}
public protocol ChannelRefMut: ChannelRef, ~Copyable {
	mutating func _withChannelMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Channel_mut) throws -> R) throws -> R
}
extension Channel: ChannelRefMut {
	@inlinable public func _withChannel<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Channel_ref) throws -> R) throws -> R
	@inlinable public func _withChannelMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Channel_mut) throws -> R) throws -> R
}
extension Ref: ChannelRef where T == Channel {
	@inlinable public func _withChannel<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Channel_ref) throws -> R) throws -> R
}
extension RefMut: ChannelRef, ChannelRefMut where T == Channel {
	@inlinable public func _withChannel<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Channel_ref) throws -> R) throws -> R
	@inlinable public mutating func _withChannelMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Channel_mut) throws -> R) throws -> R
}
extension ChannelRef where Self: ~Copyable {}
extension ChannelRefMut where Self: ~Copyable {}
extension Ref where T == Channel {
	@inlinable public func clone() throws(CheckError) -> Channel
}
extension ChannelRefMut where Self: ~Copyable {
	@inlinable public mutating func clear() throws(CheckError)
}
extension ChannelRef where Self: ~Copyable {
	@inlinable public func send(_ payload: Bytes) throws(CheckError)
}
extension ChannelRef where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public func recv() async throws -> Bytes
}
extension ChannelRef where Self: ~Copyable {
	@inlinable public func notify(_ waker: @escaping @Sendable () -> Void) throws(CheckError)
}
extension ChannelRef where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public func sendLater(_ payload: Bytes) async throws
}
extension ChannelRef where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public func tagged(_ tag: borrowing Ref<RustStr>) async throws -> Swift.String
}
extension ChannelRef where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public func itemized(_ items: borrowing Swift.Span<Swift.UInt32>?) async throws -> Swift.UInt
}
extension ChannelRef where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public func pollTake() async throws -> Bytes
}
extension ChannelRefMut where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public mutating func pollMeasure(_ extra: Swift.UInt) async throws -> Swift.UInt
}
extension ChannelRef where Self: ~Copyable {
	@inlinable public func listen(_ cx: @escaping @Sendable () -> Void) throws(CheckError)
}
extension ChannelRef where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public func recvSized() async throws -> (Bytes, Swift.UInt)
}
extension ChannelRef where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public func recvNonempty() async throws -> Bytes
}
extension ChannelRef where Self: ~Copyable {
	@inlinable public func feed() throws(CheckError) -> Feed
}
extension ChannelRef where Self: ~Copyable {
	@inlinable public func sendFromThread(_ payload: Bytes) throws(CheckError)
}
public struct Channel: ~Copyable, @unchecked Sendable {
	@inlinable public func clone() throws(CheckError) -> Channel
	@inlinable public static func `default`() -> Channel
	@inlinable public static func new() -> Channel
}
public final class Gap: @unchecked Sendable, CustomDebugStringConvertible, Equatable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Gap
	@inlinable public static func == (a: Gap, b: Gap) -> Swift.Bool
	@inlinable public static func new(_ wide: Swift.UInt64, _ narrow: Swift.UInt8) -> Gap
	@inlinable public func sum() throws(CheckError) -> Swift.UInt64
}
public final class Berth: @unchecked Sendable, CustomDebugStringConvertible {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Berth
	@inlinable public static func new(_ at: Swift.UInt32?) -> Berth
	@inlinable public func at() throws(CheckError) -> Swift.UInt32?
}
public final class Mark: @unchecked Sendable, CustomDebugStringConvertible, Equatable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Mark
	@inlinable public static func == (a: Mark, b: Mark) -> Swift.Bool
	@inlinable public static func of(_ count: Swift.UInt64) -> Mark
	@inlinable public func count() throws(CheckError) -> Swift.UInt64
	@inlinable public func add(_ by: Swift.UInt64) throws(CheckError)
}
public protocol HaspRef: ~Copyable {
	func _withHasp<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hasp_ref) throws -> R) throws -> R
}
public protocol HaspRefMut: HaspRef, ~Copyable {
	mutating func _withHaspMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hasp_mut) throws -> R) throws -> R
}
extension Hasp: HaspRefMut {
	@inlinable public func _withHasp<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hasp_ref) throws -> R) throws -> R
	@inlinable public func _withHaspMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hasp_mut) throws -> R) throws -> R
}
extension Ref: HaspRef where T == Hasp {
	@inlinable public func _withHasp<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hasp_ref) throws -> R) throws -> R
}
extension RefMut: HaspRef, HaspRefMut where T == Hasp {
	@inlinable public func _withHasp<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hasp_ref) throws -> R) throws -> R
	@inlinable public mutating func _withHaspMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hasp_mut) throws -> R) throws -> R
}
extension HaspRef where Self: ~Copyable {}
extension HaspRefMut where Self: ~Copyable {}
extension HaspRef where Self: ~Copyable {
	@inlinable public func set() throws(CheckError) -> Swift.Bool
}
public struct Hasp: ~Copyable, @unchecked Sendable {
	@inlinable public static func `default`() -> Hasp
}
public protocol MessageRef: ~Copyable {
	func _withMessage<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Message_ref) throws -> R) throws -> R
}
public protocol MessageRefMut: MessageRef, ~Copyable {
	mutating func _withMessageMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Message_mut) throws -> R) throws -> R
}
extension Message: MessageRefMut {
	@inlinable public func _withMessage<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Message_ref) throws -> R) throws -> R
	@inlinable public func _withMessageMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Message_mut) throws -> R) throws -> R
}
extension Ref: MessageRef where T == Message {
	@inlinable public func _withMessage<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Message_ref) throws -> R) throws -> R
}
extension RefMut: MessageRef, MessageRefMut where T == Message {
	@inlinable public func _withMessage<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Message_ref) throws -> R) throws -> R
	@inlinable public mutating func _withMessageMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Message_mut) throws -> R) throws -> R
}
extension MessageRef where Self: ~Copyable {}
extension MessageRefMut where Self: ~Copyable {}
extension Ref where T == Message {
	@inlinable public var debugDescription: Swift.String { get }
}
extension Ref where T == Message {
	@inlinable public func clone() throws(CheckError) -> Message
}
extension MessageRef where Self: ~Copyable {
	@inlinable public var stampGet: Stamp? { get }
}
extension MessageRefMut where Self: ~Copyable {
	@inlinable public mutating func stampSet(_ value: Stamp?) throws(CheckError)
}
extension MessageRef where Self: ~Copyable {
	@inlinable public var payloadGet: Ref<RustSliceU8> { get }
}
extension MessageRefMut where Self: ~Copyable {
	@inlinable public mutating func payloadSet(_ value: Bytes) throws(CheckError)
}
extension MessageRef where Self: ~Copyable {
	@inlinable public func sent() throws(CheckError) -> Swift.Bool
}
public struct Message: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Message
	@inlinable public static func new(_ stamp: Stamp?, _ payload: Bytes) -> Message
}
public protocol NodeRef: ~Copyable {
	func _withNode<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Node_ref) throws -> R) throws -> R
}
public protocol NodeRefMut: NodeRef, ~Copyable {
	mutating func _withNodeMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Node_mut) throws -> R) throws -> R
}
extension Node: NodeRefMut {
	@inlinable public func _withNode<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Node_ref) throws -> R) throws -> R
	@inlinable public func _withNodeMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Node_mut) throws -> R) throws -> R
}
extension Ref: NodeRef where T == Node {
	@inlinable public func _withNode<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Node_ref) throws -> R) throws -> R
}
extension RefMut: NodeRef, NodeRefMut where T == Node {
	@inlinable public func _withNode<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Node_ref) throws -> R) throws -> R
	@inlinable public mutating func _withNodeMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Node_mut) throws -> R) throws -> R
}
extension NodeRef where Self: ~Copyable {}
extension NodeRefMut where Self: ~Copyable {}
extension Ref where T == Node {
	@inlinable public var debugDescription: Swift.String { get }
}
extension NodeRef where Self: ~Copyable {
	@inlinable public var valueGet: Swift.UInt64 { get }
}
extension NodeRefMut where Self: ~Copyable {
	@inlinable public mutating func valueSet(_ value: Swift.UInt64) throws(CheckError)
}
extension NodeRef where Self: ~Copyable {
	@inlinable public func nextGet() throws(CheckError) -> Ref<Node>?
}
extension NodeRefMut where Self: ~Copyable {
	@inlinable public mutating func nextSet(_ value: consuming Node?) throws(CheckError)
}
extension NodeRefMut where Self: ~Copyable {
	@inlinable public mutating func push(_ value: Swift.UInt64) throws(CheckError)
}
extension NodeRef where Self: ~Copyable {
	@inlinable public func sum() throws(CheckError) -> Swift.UInt64
}
public struct Node: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func new(_ value: Swift.UInt64, _ next: consuming Node?) throws(CheckError) -> Node
}
public protocol TallyRef: ~Copyable {
	func _withTally<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tally_ref) throws -> R) throws -> R
}
public protocol TallyRefMut: TallyRef, ~Copyable {
	mutating func _withTallyMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tally_mut) throws -> R) throws -> R
}
extension Tally: TallyRefMut {
	@inlinable public func _withTally<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tally_ref) throws -> R) throws -> R
	@inlinable public func _withTallyMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tally_mut) throws -> R) throws -> R
}
extension Ref: TallyRef where T == Tally {
	@inlinable public func _withTally<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tally_ref) throws -> R) throws -> R
}
extension RefMut: TallyRef, TallyRefMut where T == Tally {
	@inlinable public func _withTally<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tally_ref) throws -> R) throws -> R
	@inlinable public mutating func _withTallyMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tally_mut) throws -> R) throws -> R
}
extension TallyRef where Self: ~Copyable {}
extension TallyRefMut where Self: ~Copyable {}
extension Ref where T == Tally {
	@inlinable public var debugDescription: Swift.String { get }
}
extension TallyRef where Self: ~Copyable {
	@inlinable public func bump() throws(CheckError) -> Swift.UInt32
}
extension TallyRef where Self: ~Copyable {
	@inlinable public func holdDropping(_ log: any Log, _ barrier: borrowing some BarrierRef & ~Copyable) throws(CheckError) -> Swift.UInt32
}
public struct Tally: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: borrowing Tally, b: borrowing Tally) -> Swift.Bool
	@inlinable public static func `default`() -> Tally
	@inlinable public static func new() -> Tally
	@inlinable nonisolated(nonsending) public func bumpLater() async throws -> Swift.UInt32
}
#if compiler(>=6.4)
extension Tally: Equatable {}
#endif
public protocol TalliesRef: ~Copyable {
	func _withTallies<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tallies_ref) throws -> R) throws -> R
}
public protocol TalliesRefMut: TalliesRef, ~Copyable {
	mutating func _withTalliesMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tallies_mut) throws -> R) throws -> R
}
extension Tallies: TalliesRefMut {
	@inlinable public func _withTallies<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tallies_ref) throws -> R) throws -> R
	@inlinable public func _withTalliesMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tallies_mut) throws -> R) throws -> R
}
extension Ref: TalliesRef where T == Tallies {
	@inlinable public func _withTallies<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tallies_ref) throws -> R) throws -> R
}
extension RefMut: TalliesRef, TalliesRefMut where T == Tallies {
	@inlinable public func _withTallies<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tallies_ref) throws -> R) throws -> R
	@inlinable public mutating func _withTalliesMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tallies_mut) throws -> R) throws -> R
}
extension TalliesRef where Self: ~Copyable {}
extension TalliesRefMut where Self: ~Copyable {}
extension TalliesRef where Self: ~Copyable {
	@inlinable public func first() throws(CheckError) -> Ref<Tally>
}
extension TalliesRef where Self: ~Copyable {
	@inlinable public func meters() throws(CheckError) -> Ref<Meters>
}
public struct Tallies: ~Copyable, @unchecked Sendable {
	@inlinable public static func `default`() -> Tallies
	@inlinable public static func new() -> Tallies
}
public protocol LocalRef: ~Copyable {
	func _withLocal<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Local_ref) throws -> R) throws -> R
}
public protocol LocalRefMut: LocalRef, ~Copyable {
	mutating func _withLocalMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Local_mut) throws -> R) throws -> R
}
extension Local: LocalRefMut {
	@inlinable public func _withLocal<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Local_ref) throws -> R) throws -> R
	@inlinable public func _withLocalMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Local_mut) throws -> R) throws -> R
}
extension Ref: LocalRef where T == Local {
	@inlinable public func _withLocal<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Local_ref) throws -> R) throws -> R
}
extension RefMut: LocalRef, LocalRefMut where T == Local {
	@inlinable public func _withLocal<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Local_ref) throws -> R) throws -> R
	@inlinable public mutating func _withLocalMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Local_mut) throws -> R) throws -> R
}
extension LocalRef where Self: ~Copyable {}
extension LocalRefMut where Self: ~Copyable {}
extension Ref where T == Local {
	@inlinable public func clone() throws(CheckError) -> Local
}
extension LocalRef where Self: ~Copyable {
	@inlinable public func view() throws(CheckError) -> Ref<Local>
}
extension LocalRefMut where Self: ~Copyable {
	@inlinable public mutating func viewMut() throws(CheckError) -> RefMut<Local>
}
extension LocalRef where Self: ~Copyable {
	@inlinable public func bump() throws(CheckError) -> Swift.UInt32
}
extension LocalRef where Self: ~Copyable {
	@inlinable public func share() throws(CheckError) -> Local
}
extension LocalRef where Self: ~Copyable {
	@inlinable public func visit(_ f: @Sendable () -> Swift.UInt32) throws(CheckError) -> Swift.UInt32
}
extension LocalRef where Self: ~Copyable {
	@inlinable public func threadNumber() throws(CheckError) -> Swift.UInt64
}
extension LocalRef where Self: ~Copyable {
	@inlinable public func onOwnThread() throws(CheckError) -> Swift.Bool
}
public struct Local: ~Copyable {
	@inlinable public func clone() throws(CheckError) -> Local
	@inlinable public static func == (a: borrowing Local, b: borrowing Local) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
	@inlinable public static func `default`() -> Local
	@inlinable public static func new() -> Local
	@inlinable nonisolated(nonsending) public func later() async throws -> Swift.UInt32
	@inlinable nonisolated(nonsending) public func pollCount() async throws -> Swift.UInt32
}
#if compiler(>=6.4)
extension Local: Hashable {}
#endif
public final class Badge: Equatable {
	@inlinable public func clone() throws(CheckError) -> Badge
	@inlinable public static func == (a: Badge, b: Badge) -> Swift.Bool
	@inlinable public static func `default`() -> Badge
	@inlinable public func onOwnThread() throws(CheckError) -> Swift.Bool
}
public protocol FudgedRef: ~Copyable {
	func _withFudged<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fudged_ref) throws -> R) throws -> R
}
public protocol FudgedRefMut: FudgedRef, ~Copyable {
	mutating func _withFudgedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fudged_mut) throws -> R) throws -> R
}
extension Fudged: FudgedRefMut {
	@inlinable public func _withFudged<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fudged_ref) throws -> R) throws -> R
	@inlinable public func _withFudgedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fudged_mut) throws -> R) throws -> R
}
extension Ref: FudgedRef where T == Fudged {
	@inlinable public func _withFudged<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fudged_ref) throws -> R) throws -> R
}
extension RefMut: FudgedRef, FudgedRefMut where T == Fudged {
	@inlinable public func _withFudged<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fudged_ref) throws -> R) throws -> R
	@inlinable public mutating func _withFudgedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fudged_mut) throws -> R) throws -> R
}
extension FudgedRef where Self: ~Copyable {}
extension FudgedRefMut where Self: ~Copyable {}
extension Ref where T == Fudged {
	@inlinable public var debugDescription: Swift.String { get }
}
extension Ref where T == Fudged {
	@inlinable public func clone() throws(CheckError) -> Fudged
}
extension FudgedRef where Self: ~Copyable {
	@inlinable public func n() throws(CheckError) -> Swift.UInt64
}
public struct Fudged: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Fudged
	@inlinable public static func new(_ n: Swift.UInt64) -> Fudged
}
public protocol PlainRef: ~Copyable {
	func _withPlain<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Plain_ref) throws -> R) throws -> R
}
public protocol PlainRefMut: PlainRef, ~Copyable {
	mutating func _withPlainMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Plain_mut) throws -> R) throws -> R
}
extension Plain: PlainRefMut {
	@inlinable public func _withPlain<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Plain_ref) throws -> R) throws -> R
	@inlinable public func _withPlainMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Plain_mut) throws -> R) throws -> R
}
extension Ref: PlainRef where T == Plain {
	@inlinable public func _withPlain<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Plain_ref) throws -> R) throws -> R
}
extension RefMut: PlainRef, PlainRefMut where T == Plain {
	@inlinable public func _withPlain<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Plain_ref) throws -> R) throws -> R
	@inlinable public mutating func _withPlainMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Plain_mut) throws -> R) throws -> R
}
extension PlainRef where Self: ~Copyable {}
extension PlainRefMut where Self: ~Copyable {}
extension Ref where T == Plain {
	@inlinable public var debugDescription: Swift.String { get }
}
extension PlainRef where Self: ~Copyable {
	@inlinable public var nGet: Swift.UInt64 { get }
}
extension PlainRefMut where Self: ~Copyable {
	@inlinable public mutating func nSet(_ value: Swift.UInt64) throws(CheckError)
}
extension PlainRef where Self: ~Copyable {
	@inlinable public var onGet: Swift.Bool { get }
}
extension PlainRefMut where Self: ~Copyable {
	@inlinable public mutating func onSet(_ value: Swift.Bool) throws(CheckError)
}
extension PlainRef where Self: ~Copyable {
	@inlinable public func count() throws(CheckError) -> Swift.UInt64
}
extension PlainRefMut where Self: ~Copyable {
	@inlinable public mutating func recount(_ n: Swift.UInt64) throws(CheckError)
}
extension PlainRef where Self: ~Copyable {
	@inlinable public func steps() throws(CheckError) -> Swift.UInt64
}
extension PlainRef where Self: ~Copyable {
	@inlinable public func locals() throws(CheckError) -> Swift.UInt32
}
extension PlainRef where Self: ~Copyable {
	@inlinable public func visit() throws(CheckError) -> Swift.UInt32
}
extension PlainRef where Self: ~Copyable {
	@inlinable public func again() throws(CheckError) -> Plain
}
extension PlainRef where Self: ~Copyable {
	@inlinable public func againIfOn() throws(CheckError) -> Plain?
}
extension PlainRef where Self: ~Copyable {
	@inlinable public func fields() throws(CheckError) -> PlainFields
}
extension PlainRef where Self: ~Copyable {
	@inlinable public func state() throws(CheckError) -> PlainState
}
extension PlainRef where Self: ~Copyable {
	@inlinable public func beside(_ text: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> FixedArray2<Swift.UInt64>
}
public struct Plain: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: borrowing Plain, b: borrowing Plain) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
	@inlinable public static func new(_ n: Swift.UInt64, _ on: Swift.Bool) -> Plain
}
#if compiler(>=6.4)
extension Plain: Hashable {}
#endif
public protocol PlainStateRef: ~Copyable {
	func _withPlainState<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_PlainState_ref) throws -> R) throws -> R
}
public protocol PlainStateRefMut: PlainStateRef, ~Copyable {
	mutating func _withPlainStateMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_PlainState_mut) throws -> R) throws -> R
}
extension PlainState: PlainStateRefMut {
	@inlinable public func _withPlainState<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_PlainState_ref) throws -> R) throws -> R
	@inlinable public func _withPlainStateMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_PlainState_mut) throws -> R) throws -> R
}
extension Ref: PlainStateRef where T == PlainState {
	@inlinable public func _withPlainState<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_PlainState_ref) throws -> R) throws -> R
}
extension RefMut: PlainStateRef, PlainStateRefMut where T == PlainState {
	@inlinable public func _withPlainState<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_PlainState_ref) throws -> R) throws -> R
	@inlinable public mutating func _withPlainStateMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_PlainState_mut) throws -> R) throws -> R
}
extension PlainStateRef where Self: ~Copyable {}
extension PlainStateRefMut where Self: ~Copyable {}
extension Ref where T == PlainState {
	@inlinable public var debugDescription: Swift.String { get }
}
public struct PlainState: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: borrowing PlainState, b: borrowing PlainState) -> Swift.Bool
}
#if compiler(>=6.4)
extension PlainState: Equatable {}
#endif
public protocol LabeledRef: ~Copyable {
	func _withLabeled<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Labeled_ref) throws -> R) throws -> R
}
public protocol LabeledRefMut: LabeledRef, ~Copyable {
	mutating func _withLabeledMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Labeled_mut) throws -> R) throws -> R
}
extension Labeled: LabeledRefMut {
	@inlinable public func _withLabeled<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Labeled_ref) throws -> R) throws -> R
	@inlinable public func _withLabeledMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Labeled_mut) throws -> R) throws -> R
}
extension Ref: LabeledRef where T == Labeled {
	@inlinable public func _withLabeled<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Labeled_ref) throws -> R) throws -> R
}
extension RefMut: LabeledRef, LabeledRefMut where T == Labeled {
	@inlinable public func _withLabeled<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Labeled_ref) throws -> R) throws -> R
	@inlinable public mutating func _withLabeledMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Labeled_mut) throws -> R) throws -> R
}
extension LabeledRef where Self: ~Copyable {}
extension LabeledRefMut where Self: ~Copyable {}
extension Ref where T == Labeled {
	@inlinable public var debugDescription: Swift.String { get }
}
extension LabeledRef where Self: ~Copyable {
	@inlinable public func label() throws(CheckError) -> Ref<RustStr>
}
public struct Labeled: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: borrowing Labeled, b: borrowing Labeled) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
	@inlinable public static func new(_ label: Swift.String) -> Labeled
}
#if compiler(>=6.4)
extension Labeled: Hashable {}
#endif
public protocol GaugeRef: ~Copyable {
	func _withGauge<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Gauge_ref) throws -> R) throws -> R
}
public protocol GaugeRefMut: GaugeRef, ~Copyable {
	mutating func _withGaugeMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Gauge_mut) throws -> R) throws -> R
}
extension Gauge: GaugeRefMut {
	@inlinable public func _withGauge<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Gauge_ref) throws -> R) throws -> R
	@inlinable public func _withGaugeMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Gauge_mut) throws -> R) throws -> R
}
extension Ref: GaugeRef where T == Gauge {
	@inlinable public func _withGauge<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Gauge_ref) throws -> R) throws -> R
}
extension RefMut: GaugeRef, GaugeRefMut where T == Gauge {
	@inlinable public func _withGauge<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Gauge_ref) throws -> R) throws -> R
	@inlinable public mutating func _withGaugeMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Gauge_mut) throws -> R) throws -> R
}
extension GaugeRef where Self: ~Copyable {}
extension GaugeRefMut where Self: ~Copyable {}
extension Ref where T == Gauge {
	@inlinable public func clone() throws(CheckError) -> Gauge
}
extension GaugeRef where Self: ~Copyable {
	@inlinable public func set(_ level: Swift.UInt64) throws(CheckError)
}
extension GaugeRef where Self: ~Copyable {
	@inlinable public func level() throws(CheckError) -> Swift.UInt64
}
extension GaugeRef where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public func later() async throws -> Swift.UInt64
}
extension GaugeRef where Self: ~Copyable {
	@inlinable nonisolated(nonsending) public func reaches(_ this: Swift.UInt64) async throws -> Swift.Bool
}
public struct Gauge: ~Copyable, @unchecked Sendable {
	@inlinable public func clone() throws(CheckError) -> Gauge
	@inlinable public static func new(_ level: Swift.UInt64) -> Gauge
	@inlinable public consuming func intoLevel() throws(CheckError) -> Swift.UInt64
}
public protocol LatchRef: ~Copyable {
	func _withLatch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Latch_ref) throws -> R) throws -> R
}
public protocol LatchRefMut: LatchRef, ~Copyable {
	mutating func _withLatchMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Latch_mut) throws -> R) throws -> R
}
extension Latch: LatchRefMut {
	@inlinable public func _withLatch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Latch_ref) throws -> R) throws -> R
	@inlinable public func _withLatchMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Latch_mut) throws -> R) throws -> R
}
extension Ref: LatchRef where T == Latch {
	@inlinable public func _withLatch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Latch_ref) throws -> R) throws -> R
}
extension RefMut: LatchRef, LatchRefMut where T == Latch {
	@inlinable public func _withLatch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Latch_ref) throws -> R) throws -> R
	@inlinable public mutating func _withLatchMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Latch_mut) throws -> R) throws -> R
}
extension LatchRef where Self: ~Copyable {}
extension LatchRefMut where Self: ~Copyable {}
extension Ref where T == Latch {
	@inlinable public func clone() throws(CheckError) -> Latch
}
extension LatchRef where Self: ~Copyable {
	@inlinable public func set(_ value: Swift.UInt32) throws(CheckError) -> Swift.Bool
}
extension LatchRef where Self: ~Copyable {
	@inlinable public func get() throws(CheckError) -> Swift.UInt32?
}
public struct Latch: ~Copyable, @unchecked Sendable {
	@inlinable public func clone() throws(CheckError) -> Latch
	@inlinable public static func `default`() -> Latch
}
public protocol TokenRef: ~Copyable {
	func _withToken<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Token_ref) throws -> R) throws -> R
}
public protocol TokenRefMut: TokenRef, ~Copyable {
	mutating func _withTokenMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Token_mut) throws -> R) throws -> R
}
extension Token: TokenRefMut {
	@inlinable public func _withToken<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Token_ref) throws -> R) throws -> R
	@inlinable public func _withTokenMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Token_mut) throws -> R) throws -> R
}
extension Ref: TokenRef where T == Token {
	@inlinable public func _withToken<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Token_ref) throws -> R) throws -> R
}
extension RefMut: TokenRef, TokenRefMut where T == Token {
	@inlinable public func _withToken<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Token_ref) throws -> R) throws -> R
	@inlinable public mutating func _withTokenMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Token_mut) throws -> R) throws -> R
}
extension TokenRef where Self: ~Copyable {}
extension TokenRefMut where Self: ~Copyable {}
extension Ref where T == Token {
	@inlinable public func clone() throws(CheckError) -> Token
}
extension TokenRef where Self: ~Copyable {
	@inlinable public var idGet: Swift.UInt32 { get }
}
extension TokenRefMut where Self: ~Copyable {
	@inlinable public mutating func idSet(_ value: Swift.UInt32) throws(CheckError)
}
extension TokenRef where Self: ~Copyable {
	@inlinable public func twice() throws(CheckError) -> UniqueArray<Token>
}
public struct Token: ~Copyable, @unchecked Sendable {
	@inlinable public func clone() throws(CheckError) -> Token
	@inlinable public static func new(_ id: Swift.UInt32) -> Token
}
public protocol StackRef: ~Copyable {
	func _withStack<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Stack_ref) throws -> R) throws -> R
}
public protocol StackRefMut: StackRef, ~Copyable {
	mutating func _withStackMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Stack_mut) throws -> R) throws -> R
}
extension Stack: StackRefMut {
	@inlinable public func _withStack<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Stack_ref) throws -> R) throws -> R
	@inlinable public func _withStackMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Stack_mut) throws -> R) throws -> R
}
extension Ref: StackRef where T == Stack {
	@inlinable public func _withStack<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Stack_ref) throws -> R) throws -> R
}
extension RefMut: StackRef, StackRefMut where T == Stack {
	@inlinable public func _withStack<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Stack_ref) throws -> R) throws -> R
	@inlinable public mutating func _withStackMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Stack_mut) throws -> R) throws -> R
}
extension StackRef where Self: ~Copyable {}
extension StackRefMut where Self: ~Copyable {}
extension Ref where T == Stack {
	@inlinable public var debugDescription: Swift.String { get }
}
extension StackRefMut where Self: ~Copyable {
	@inlinable public mutating func push(_ item: consuming Counter) throws(CheckError)
}
extension StackRefMut where Self: ~Copyable {
	@inlinable public mutating func pop() throws(CheckError) -> Counter?
}
extension StackRef where Self: ~Copyable {
	@inlinable public func depth() throws(CheckError) -> Swift.UInt
}
extension StackRef where Self: ~Copyable {
	@inlinable public func depthPastPoint(_ from: Point) throws(CheckError) -> Swift.UInt64
}
extension StackRef where Self: ~Copyable {
	@inlinable public func depthPastCounter(_ from: borrowing some CounterRef & ~Copyable) throws(CheckError) -> Swift.UInt64
}
extension StackRef where Self: ~Copyable {
	@inlinable public func depthPastSize(_ from: Size) throws(CheckError) -> Swift.UInt64
}
extension StackRef where Self: ~Copyable {
	@inlinable public func depthPastWrapU32(_ from: WrapU32) throws(CheckError) -> Swift.UInt64
}
extension StackRef where Self: ~Copyable {
	@inlinable public func depthPastPolarPoint(_ from: PolarPoint) throws(CheckError) -> Swift.UInt64
}
public struct Stack: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func `default`() -> Stack
	@inlinable public static func new() -> Stack
}
public protocol RefusalRef: ~Copyable {
	func _withRefusal<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Refusal_ref) throws -> R) throws -> R
}
public protocol RefusalRefMut: RefusalRef, ~Copyable {
	mutating func _withRefusalMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Refusal_mut) throws -> R) throws -> R
}
extension Refusal: RefusalRefMut {
	@inlinable public func _withRefusal<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Refusal_ref) throws -> R) throws -> R
	@inlinable public func _withRefusalMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Refusal_mut) throws -> R) throws -> R
}
extension Ref: RefusalRef where T == Refusal {
	@inlinable public func _withRefusal<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Refusal_ref) throws -> R) throws -> R
}
extension RefMut: RefusalRef, RefusalRefMut where T == Refusal {
	@inlinable public func _withRefusal<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Refusal_ref) throws -> R) throws -> R
	@inlinable public mutating func _withRefusalMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Refusal_mut) throws -> R) throws -> R
}
extension RefusalRef where Self: ~Copyable {}
extension RefusalRefMut where Self: ~Copyable {}
extension Ref where T == Refusal {
	@inlinable public var description: Swift.String { get }
}
extension Ref where T == Refusal {
	@inlinable public var debugDescription: Swift.String { get }
}
public final class Refusal: @unchecked Sendable, CustomStringConvertible, CustomDebugStringConvertible {
	@inlinable public var description: Swift.String { get }
	@inlinable public var debugDescription: Swift.String { get }
}
public protocol FaultRef: ~Copyable {
	func _withFault<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fault_ref) throws -> R) throws -> R
}
public protocol FaultRefMut: FaultRef, ~Copyable {
	mutating func _withFaultMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fault_mut) throws -> R) throws -> R
}
extension Fault: FaultRefMut {
	@inlinable public func _withFault<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fault_ref) throws -> R) throws -> R
	@inlinable public func _withFaultMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fault_mut) throws -> R) throws -> R
}
extension Ref: FaultRef where T == Fault {
	@inlinable public func _withFault<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fault_ref) throws -> R) throws -> R
}
extension RefMut: FaultRef, FaultRefMut where T == Fault {
	@inlinable public func _withFault<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fault_ref) throws -> R) throws -> R
	@inlinable public mutating func _withFaultMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Fault_mut) throws -> R) throws -> R
}
extension FaultRef where Self: ~Copyable {}
extension FaultRefMut where Self: ~Copyable {}
extension Ref where T == Fault {
	@inlinable public var description: Swift.String { get }
}
extension Ref where T == Fault {
	@inlinable public var debugDescription: Swift.String { get }
}
public final class Fault: @unchecked Sendable, CustomStringConvertible, CustomDebugStringConvertible {
	@inlinable public var description: Swift.String { get }
	@inlinable public var debugDescription: Swift.String { get }
}
public protocol CRef: ~Copyable {
	func _withC<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_c_ref) throws -> R) throws -> R
}
public protocol CRefMut: CRef, ~Copyable {
	mutating func _withCMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_c_mut) throws -> R) throws -> R
}
extension C: CRefMut {
	@inlinable public func _withC<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_c_ref) throws -> R) throws -> R
	@inlinable public func _withCMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_c_mut) throws -> R) throws -> R
}
extension Ref: CRef where T == C {
	@inlinable public func _withC<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_c_ref) throws -> R) throws -> R
}
extension RefMut: CRef, CRefMut where T == C {
	@inlinable public func _withC<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_c_ref) throws -> R) throws -> R
	@inlinable public mutating func _withCMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_c_mut) throws -> R) throws -> R
}
extension CRef where Self: ~Copyable {}
extension CRefMut where Self: ~Copyable {}
extension Ref where T == C {
	@inlinable public var debugDescription: Swift.String { get }
}
public struct C: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: borrowing C, b: borrowing C) -> Swift.Bool
	@inlinable public static func new(_ value: Swift.UInt8) -> C
}
#if compiler(>=6.4)
extension C: Equatable {}
#endif
public protocol QuantityRef: ~Copyable {
	func _withQuantity<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Quantity_ref) throws -> R) throws -> R
}
public protocol QuantityRefMut: QuantityRef, ~Copyable {
	mutating func _withQuantityMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Quantity_mut) throws -> R) throws -> R
}
extension Quantity: QuantityRefMut {
	@inlinable public func _withQuantity<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Quantity_ref) throws -> R) throws -> R
	@inlinable public func _withQuantityMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Quantity_mut) throws -> R) throws -> R
}
extension Ref: QuantityRef where T == Quantity {
	@inlinable public func _withQuantity<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Quantity_ref) throws -> R) throws -> R
}
extension RefMut: QuantityRef, QuantityRefMut where T == Quantity {
	@inlinable public func _withQuantity<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Quantity_ref) throws -> R) throws -> R
	@inlinable public mutating func _withQuantityMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Quantity_mut) throws -> R) throws -> R
}
extension QuantityRef where Self: ~Copyable {}
extension QuantityRefMut where Self: ~Copyable {}
extension Ref where T == Quantity {
	@inlinable public var debugDescription: Swift.String { get }
}
public struct Quantity: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: borrowing Quantity, b: borrowing Quantity) -> Swift.Bool
	@inlinable public static func < (a: borrowing Quantity, b: borrowing Quantity) throws(CheckError) -> Swift.Bool
	@inlinable public static func <= (a: borrowing Quantity, b: borrowing Quantity) throws(CheckError) -> Swift.Bool
	@inlinable public static func > (a: borrowing Quantity, b: borrowing Quantity) throws(CheckError) -> Swift.Bool
	@inlinable public static func >= (a: borrowing Quantity, b: borrowing Quantity) throws(CheckError) -> Swift.Bool
	@inlinable public static func new(_ value: Swift.Int64, _ unit: Swift.Unicode.Scalar) -> Quantity
}
#if compiler(>=6.4)
extension Quantity: Equatable {}
#endif
public protocol PassRef: ~Copyable {
	func _withPass<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pass_ref) throws -> R) throws -> R
}
public protocol PassRefMut: PassRef, ~Copyable {
	mutating func _withPassMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pass_mut) throws -> R) throws -> R
}
extension Pass: PassRefMut {
	@inlinable public func _withPass<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pass_ref) throws -> R) throws -> R
	@inlinable public func _withPassMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pass_mut) throws -> R) throws -> R
}
extension Ref: PassRef where T == Pass {
	@inlinable public func _withPass<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pass_ref) throws -> R) throws -> R
}
extension RefMut: PassRef, PassRefMut where T == Pass {
	@inlinable public func _withPass<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pass_ref) throws -> R) throws -> R
	@inlinable public mutating func _withPassMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pass_mut) throws -> R) throws -> R
}
extension PassRef where Self: ~Copyable {}
extension PassRefMut where Self: ~Copyable {}
extension Ref where T == Pass {
	@inlinable public var debugDescription: Swift.String { get }
}
public struct Pass: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: borrowing Pass, b: borrowing Pass) -> Swift.Bool
	@inlinable public static func < (a: borrowing Pass, b: borrowing Pass) throws(CheckError) -> Swift.Bool
	@inlinable public static func <= (a: borrowing Pass, b: borrowing Pass) throws(CheckError) -> Swift.Bool
	@inlinable public static func > (a: borrowing Pass, b: borrowing Pass) throws(CheckError) -> Swift.Bool
	@inlinable public static func >= (a: borrowing Pass, b: borrowing Pass) throws(CheckError) -> Swift.Bool
	@inlinable public static func new(_ number: Swift.UInt32) -> Pass
	@inlinable public consuming func redeem() throws(CheckError) -> Swift.UInt32
}
#if compiler(>=6.4)
extension Pass: Equatable {}
#endif
public protocol KeyRef: ~Copyable {
	func _withKey<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Key_ref) throws -> R) throws -> R
}
public protocol KeyRefMut: KeyRef, ~Copyable {
	mutating func _withKeyMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Key_mut) throws -> R) throws -> R
}
extension Key: KeyRefMut {
	@inlinable public func _withKey<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Key_ref) throws -> R) throws -> R
	@inlinable public func _withKeyMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Key_mut) throws -> R) throws -> R
}
extension Ref: KeyRef where T == Key {
	@inlinable public func _withKey<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Key_ref) throws -> R) throws -> R
}
extension RefMut: KeyRef, KeyRefMut where T == Key {
	@inlinable public func _withKey<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Key_ref) throws -> R) throws -> R
	@inlinable public mutating func _withKeyMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Key_mut) throws -> R) throws -> R
}
extension KeyRef where Self: ~Copyable {}
extension KeyRefMut where Self: ~Copyable {}
extension Ref where T == Key {
	@inlinable public var debugDescription: Swift.String { get }
}
extension Ref where T == Key {
	@inlinable public func clone() throws(CheckError) -> Key
}
extension KeyRef where Self: ~Copyable {
	@inlinable public func hashOf() throws(CheckError) -> Swift.UInt64
}
public struct Key: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Key
	@inlinable public static func == (a: borrowing Key, b: borrowing Key) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
	@inlinable public static func new(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Key
}
#if compiler(>=6.4)
extension Key: Hashable {}
#endif
public protocol PinboardRef: ~Copyable {
	func _withPinboard<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinboard_ref) throws -> R) throws -> R
}
public protocol PinboardRefMut: PinboardRef, ~Copyable {
	mutating func _withPinboardMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinboard_mut) throws -> R) throws -> R
}
extension Pinboard: PinboardRefMut {
	@inlinable public func _withPinboard<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinboard_ref) throws -> R) throws -> R
	@inlinable public func _withPinboardMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinboard_mut) throws -> R) throws -> R
}
extension Ref: PinboardRef where T == Pinboard {
	@inlinable public func _withPinboard<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinboard_ref) throws -> R) throws -> R
}
extension RefMut: PinboardRef, PinboardRefMut where T == Pinboard {
	@inlinable public func _withPinboard<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinboard_ref) throws -> R) throws -> R
	@inlinable public mutating func _withPinboardMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinboard_mut) throws -> R) throws -> R
}
extension PinboardRef where Self: ~Copyable {}
extension PinboardRefMut where Self: ~Copyable {}
extension Ref where T == Pinboard {
	@inlinable public var debugDescription: Swift.String { get }
}
extension PinboardRef where Self: ~Copyable {
	@inlinable public func post(_ text: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError)
}
extension PinboardRef where Self: ~Copyable {
	@inlinable public func posts() throws(CheckError) -> Swift.String
}
extension PinboardRef where Self: ~Copyable {
	@inlinable public func takePosts() throws(CheckError) -> Swift.String
}
extension PinboardRefMut where Self: ~Copyable {
	@inlinable public mutating func clear() throws(CheckError)
}
public struct Pinboard: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func `default`() -> Pinboard
	@inlinable public static func new() -> Pinboard
}
public protocol BookRef: ~Copyable {
	func _withBook<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Book_ref) throws -> R) throws -> R
}
public protocol BookRefMut: BookRef, ~Copyable {
	mutating func _withBookMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Book_mut) throws -> R) throws -> R
}
extension Book: BookRefMut {
	@inlinable public func _withBook<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Book_ref) throws -> R) throws -> R
	@inlinable public func _withBookMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Book_mut) throws -> R) throws -> R
}
extension Ref: BookRef where T == Book {
	@inlinable public func _withBook<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Book_ref) throws -> R) throws -> R
}
extension RefMut: BookRef, BookRefMut where T == Book {
	@inlinable public func _withBook<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Book_ref) throws -> R) throws -> R
	@inlinable public mutating func _withBookMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Book_mut) throws -> R) throws -> R
}
extension BookRef where Self: ~Copyable {}
extension BookRefMut where Self: ~Copyable {}
extension Ref where T == Book {
	@inlinable public var debugDescription: Swift.String { get }
}
extension Ref where T == Book {
	@inlinable public func clone() throws(CheckError) -> Book
}
extension BookRef where Self: ~Copyable {
	@inlinable public func title() throws(CheckError) -> Ref<RustStr>
}
extension BookRef where Self: ~Copyable {
	@inlinable public func pages() throws(CheckError) -> Swift.UInt32
}
extension BookRefMut where Self: ~Copyable {
	@inlinable public mutating func retitle(_ title: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError)
}
extension BookRef where Self: ~Copyable {
	@inlinable public func same(_ other: borrowing some BookRef & ~Copyable) throws(CheckError) -> Swift.Bool
}
public final class Book: @unchecked Sendable, CustomDebugStringConvertible, Equatable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Book
	@inlinable public static func == (a: Book, b: Book) -> Swift.Bool
	@inlinable public static func new(_ title: borrowing some View_api_str_arg & ~Copyable & ~Escapable, _ pages: Swift.UInt32) throws(CheckError) -> Book
}
public protocol UniqueKeyRef: ~Copyable {
	func _withUniqueKey<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_UniqueKey_ref) throws -> R) throws -> R
}
public protocol UniqueKeyRefMut: UniqueKeyRef, ~Copyable {
	mutating func _withUniqueKeyMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_UniqueKey_mut) throws -> R) throws -> R
}
extension UniqueKey: UniqueKeyRefMut {
	@inlinable public func _withUniqueKey<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_UniqueKey_ref) throws -> R) throws -> R
	@inlinable public func _withUniqueKeyMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_UniqueKey_mut) throws -> R) throws -> R
}
extension Ref: UniqueKeyRef where T == UniqueKey {
	@inlinable public func _withUniqueKey<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_UniqueKey_ref) throws -> R) throws -> R
}
extension RefMut: UniqueKeyRef, UniqueKeyRefMut where T == UniqueKey {
	@inlinable public func _withUniqueKey<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_UniqueKey_ref) throws -> R) throws -> R
	@inlinable public mutating func _withUniqueKeyMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_UniqueKey_mut) throws -> R) throws -> R
}
extension UniqueKeyRef where Self: ~Copyable {}
extension UniqueKeyRefMut where Self: ~Copyable {}
extension UniqueKeyRef where Self: ~Copyable {
	@inlinable public func name() throws(CheckError) -> Swift.String
}
public struct UniqueKey: ~Copyable, @unchecked Sendable {
	@inlinable public static func == (a: borrowing UniqueKey, b: borrowing UniqueKey) -> Swift.Bool
	@inlinable public static func < (a: borrowing UniqueKey, b: borrowing UniqueKey) throws(CheckError) -> Swift.Bool
	@inlinable public static func <= (a: borrowing UniqueKey, b: borrowing UniqueKey) throws(CheckError) -> Swift.Bool
	@inlinable public static func > (a: borrowing UniqueKey, b: borrowing UniqueKey) throws(CheckError) -> Swift.Bool
	@inlinable public static func >= (a: borrowing UniqueKey, b: borrowing UniqueKey) throws(CheckError) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
	@inlinable public static func new(_ name: Swift.String) -> UniqueKey
}
#if compiler(>=6.4)
extension UniqueKey: Hashable {}
#endif
public final class CopyKey: @unchecked Sendable, Hashable {
	@inlinable public func clone() throws(CheckError) -> CopyKey
	@inlinable public static func == (a: CopyKey, b: CopyKey) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
	@inlinable public static func new(_ id: Swift.UInt32) -> CopyKey
}
public protocol KeyBagRef: ~Copyable {
	func _withKeyBag<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyBag_ref) throws -> R) throws -> R
}
public protocol KeyBagRefMut: KeyBagRef, ~Copyable {
	mutating func _withKeyBagMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyBag_mut) throws -> R) throws -> R
}
extension KeyBag: KeyBagRefMut {
	@inlinable public func _withKeyBag<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyBag_ref) throws -> R) throws -> R
	@inlinable public func _withKeyBagMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyBag_mut) throws -> R) throws -> R
}
extension Ref: KeyBagRef where T == KeyBag {
	@inlinable public func _withKeyBag<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyBag_ref) throws -> R) throws -> R
}
extension RefMut: KeyBagRef, KeyBagRefMut where T == KeyBag {
	@inlinable public func _withKeyBag<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyBag_ref) throws -> R) throws -> R
	@inlinable public mutating func _withKeyBagMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_KeyBag_mut) throws -> R) throws -> R
}
extension KeyBagRef where Self: ~Copyable {}
extension KeyBagRefMut where Self: ~Copyable {}
extension KeyBagRef where Self: ~Copyable {
	@inlinable public func keyGet() throws(CheckError) -> Ref<Key>
}
extension KeyBagRefMut where Self: ~Copyable {
	@inlinable public mutating func keySet(_ value: consuming Key) throws(CheckError)
}
public struct KeyBag: ~Copyable, @unchecked Sendable {
	@inlinable public static func == (a: borrowing KeyBag, b: borrowing KeyBag) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
	@inlinable public static func new(_ key: consuming Key) throws(CheckError) -> KeyBag
}
#if compiler(>=6.4)
extension KeyBag: Hashable {}
#endif
public protocol ClashSeedRef: ~Copyable {
	func _withClashSeed<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Seed_ref) throws -> R) throws -> R
}
public protocol ClashSeedRefMut: ClashSeedRef, ~Copyable {
	mutating func _withClashSeedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Seed_mut) throws -> R) throws -> R
}
extension ClashSeed: ClashSeedRefMut {
	@inlinable public func _withClashSeed<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Seed_ref) throws -> R) throws -> R
	@inlinable public func _withClashSeedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Seed_mut) throws -> R) throws -> R
}
extension Ref: ClashSeedRef where T == ClashSeed {
	@inlinable public func _withClashSeed<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Seed_ref) throws -> R) throws -> R
}
extension RefMut: ClashSeedRef, ClashSeedRefMut where T == ClashSeed {
	@inlinable public func _withClashSeed<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Seed_ref) throws -> R) throws -> R
	@inlinable public mutating func _withClashSeedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Seed_mut) throws -> R) throws -> R
}
extension ClashSeedRef where Self: ~Copyable {}
extension ClashSeedRefMut where Self: ~Copyable {}
extension ClashSeedRef where Self: ~Copyable {
	@inlinable public func value() throws(CheckError) -> Swift.UInt32
}
extension ClashSeedRef where Self: ~Copyable {
	@inlinable public func bool() throws(CheckError) -> Swift.Bool
}
public struct ClashSeed: ~Copyable, @unchecked Sendable {
	@inlinable public static func `default`() -> ClashSeed
	@inlinable public static func default_() -> ClashSeed
}
public protocol ClashEmptyStringRef: ~Copyable {
	func _withClashEmptyString<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Empty_string_ref) throws -> R) throws -> R
}
public protocol ClashEmptyStringRefMut: ClashEmptyStringRef, ~Copyable {
	mutating func _withClashEmptyStringMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Empty_string_mut) throws -> R) throws -> R
}
extension ClashEmptyString: ClashEmptyStringRefMut {
	@inlinable public func _withClashEmptyString<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Empty_string_ref) throws -> R) throws -> R
	@inlinable public func _withClashEmptyStringMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Empty_string_mut) throws -> R) throws -> R
}
extension Ref: ClashEmptyStringRef where T == ClashEmptyString {
	@inlinable public func _withClashEmptyString<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Empty_string_ref) throws -> R) throws -> R
}
extension RefMut: ClashEmptyStringRef, ClashEmptyStringRefMut where T == ClashEmptyString {
	@inlinable public func _withClashEmptyString<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Empty_string_ref) throws -> R) throws -> R
	@inlinable public mutating func _withClashEmptyStringMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Empty_string_mut) throws -> R) throws -> R
}
extension ClashEmptyStringRef where Self: ~Copyable {}
extension ClashEmptyStringRefMut where Self: ~Copyable {}
extension ClashEmptyStringRef where Self: ~Copyable {
	@inlinable public func isEmpty() throws(CheckError) -> Swift.Bool
}
public struct ClashEmptyString: ~Copyable, @unchecked Sendable {}
public protocol ClashStoreRef: ~Copyable {
	func _withClashStore<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Store_ref) throws -> R) throws -> R
}
public protocol ClashStoreRefMut: ClashStoreRef, ~Copyable {
	mutating func _withClashStoreMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Store_mut) throws -> R) throws -> R
}
extension ClashStore: ClashStoreRefMut {
	@inlinable public func _withClashStore<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Store_ref) throws -> R) throws -> R
	@inlinable public func _withClashStoreMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Store_mut) throws -> R) throws -> R
}
extension Ref: ClashStoreRef where T == ClashStore {
	@inlinable public func _withClashStore<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Store_ref) throws -> R) throws -> R
}
extension RefMut: ClashStoreRef, ClashStoreRefMut where T == ClashStore {
	@inlinable public func _withClashStore<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Store_ref) throws -> R) throws -> R
	@inlinable public mutating func _withClashStoreMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Store_mut) throws -> R) throws -> R
}
extension ClashStoreRef where Self: ~Copyable {}
extension ClashStoreRefMut where Self: ~Copyable {}
extension ClashStoreRef where Self: ~Copyable {
	@inlinable public func free() throws(CheckError) -> Swift.UInt32
}
extension ClashStoreRef where Self: ~Copyable {
	@inlinable public func close() throws(CheckError) -> Swift.UInt32
}
extension ClashStoreRef where Self: ~Copyable {
	@inlinable public func wait() throws(CheckError)
}
extension ClashStoreRef where Self: ~Copyable {
	@inlinable public func finalize() throws(CheckError)
}
extension ClashStoreRef where Self: ~Copyable {
	@inlinable public func take(_ ticket: Ticket) throws(CheckError) -> Swift.UInt32
}
extension ClashStoreRef where Self: ~Copyable {
	@inlinable public func count() throws(CheckError) -> Swift.UInt32
}
extension ClashStoreRef where Self: ~Copyable {
	@inlinable public func `open`() throws(CheckError) -> Swift.UInt32
}
public struct ClashStore: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ count: Swift.UInt32) -> ClashStore
	@inlinable public static func take(_ ticket: Ticket) -> Swift.UInt32
	@inlinable public static func count() -> Swift.UInt32
	@inlinable public static func `open`() -> ClashStore
}
public protocol ClashReaderRef: ~Copyable {
	func _withClashReader<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Reader_ref) throws -> R) throws -> R
}
public protocol ClashReaderRefMut: ClashReaderRef, ~Copyable {
	mutating func _withClashReaderMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Reader_mut) throws -> R) throws -> R
}
extension ClashReader: ClashReaderRefMut {
	@inlinable public func _withClashReader<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Reader_ref) throws -> R) throws -> R
	@inlinable public func _withClashReaderMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Reader_mut) throws -> R) throws -> R
}
extension Ref: ClashReaderRef where T == ClashReader {
	@inlinable public func _withClashReader<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Reader_ref) throws -> R) throws -> R
}
extension RefMut: ClashReaderRef, ClashReaderRefMut where T == ClashReader {
	@inlinable public func _withClashReader<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Reader_ref) throws -> R) throws -> R
	@inlinable public mutating func _withClashReaderMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Reader_mut) throws -> R) throws -> R
}
extension ClashReaderRef where Self: ~Copyable {}
extension ClashReaderRefMut where Self: ~Copyable {}
extension ClashReaderRefMut where Self: ~Copyable {
	@inlinable public mutating func readByte() throws(CallError<ClashMalformed>) -> Swift.UInt8
}
extension ClashReaderRefMut where Self: ~Copyable {
	@inlinable public mutating func unreadByte() throws(CallError<ClashMalformed>)
}
extension ClashReaderRef where Self: ~Copyable {
	@inlinable public func wait(_ ms: Swift.UInt64) throws(CheckError)
}
public struct ClashReader: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ bytes: Bytes) -> ClashReader
}
public protocol ClashNotchRef: ~Copyable {
	func _withClashNotch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Notch_ref) throws -> R) throws -> R
}
public protocol ClashNotchRefMut: ClashNotchRef, ~Copyable {
	mutating func _withClashNotchMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Notch_mut) throws -> R) throws -> R
}
extension ClashNotch: ClashNotchRefMut {
	@inlinable public func _withClashNotch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Notch_ref) throws -> R) throws -> R
	@inlinable public func _withClashNotchMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Notch_mut) throws -> R) throws -> R
}
extension Ref: ClashNotchRef where T == ClashNotch {
	@inlinable public func _withClashNotch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Notch_ref) throws -> R) throws -> R
}
extension RefMut: ClashNotchRef, ClashNotchRefMut where T == ClashNotch {
	@inlinable public func _withClashNotch<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Notch_ref) throws -> R) throws -> R
	@inlinable public mutating func _withClashNotchMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_clash_Notch_mut) throws -> R) throws -> R
}
extension ClashNotchRef where Self: ~Copyable {}
extension ClashNotchRefMut where Self: ~Copyable {}
extension Ref where T == ClashNotch {
	@inlinable public var description: Swift.String { get }
}
extension Ref where T == ClashNotch {
	@inlinable public var debugDescription: Swift.String { get }
}
extension Ref where T == ClashNotch {
	@inlinable public func clone() throws(CheckError) -> ClashNotch
}
extension ClashNotchRef where Self: ~Copyable {
	@inlinable public func count() throws(CheckError) -> Swift.UInt32
}
public struct ClashNotch: ~Copyable, @unchecked Sendable {
	@inlinable public var description: Swift.String { get }
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> ClashNotch
	@inlinable public static func == (a: borrowing ClashNotch, b: borrowing ClashNotch) -> Swift.Bool
	@inlinable public static func < (a: borrowing ClashNotch, b: borrowing ClashNotch) throws(CheckError) -> Swift.Bool
	@inlinable public static func <= (a: borrowing ClashNotch, b: borrowing ClashNotch) throws(CheckError) -> Swift.Bool
	@inlinable public static func > (a: borrowing ClashNotch, b: borrowing ClashNotch) throws(CheckError) -> Swift.Bool
	@inlinable public static func >= (a: borrowing ClashNotch, b: borrowing ClashNotch) throws(CheckError) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
	@inlinable public static func `default`() -> ClashNotch
	@inlinable public static func new(_ count: Swift.UInt32) -> ClashNotch
}
#if compiler(>=6.4)
extension ClashNotch: Hashable {}
#endif
public protocol TlsSessionRef: ~Copyable {
	func _withTlsSession<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_tls_Session_ref) throws -> R) throws -> R
}
public protocol TlsSessionRefMut: TlsSessionRef, ~Copyable {
	mutating func _withTlsSessionMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_tls_Session_mut) throws -> R) throws -> R
}
extension TlsSession: TlsSessionRefMut {
	@inlinable public func _withTlsSession<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_tls_Session_ref) throws -> R) throws -> R
	@inlinable public func _withTlsSessionMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_tls_Session_mut) throws -> R) throws -> R
}
extension Ref: TlsSessionRef where T == TlsSession {
	@inlinable public func _withTlsSession<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_tls_Session_ref) throws -> R) throws -> R
}
extension RefMut: TlsSessionRef, TlsSessionRefMut where T == TlsSession {
	@inlinable public func _withTlsSession<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_tls_Session_ref) throws -> R) throws -> R
	@inlinable public mutating func _withTlsSessionMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_tls_Session_mut) throws -> R) throws -> R
}
extension TlsSessionRef where Self: ~Copyable {}
extension TlsSessionRefMut where Self: ~Copyable {}
extension TlsSessionRef where Self: ~Copyable {
	@inlinable public func alpn() throws(CheckError) -> Swift.String
}
extension TlsSessionRef where Self: ~Copyable {
	@inlinable public func lifetime() throws(CheckError) -> TlsPolicyLifetime
}
public struct TlsSession: ~Copyable, @unchecked Sendable {}
public protocol UrlRef: ~Copyable {
	func _withUrl<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Url_ref) throws -> R) throws -> R
}
public protocol UrlRefMut: UrlRef, ~Copyable {
	mutating func _withUrlMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Url_mut) throws -> R) throws -> R
}
extension Url: UrlRefMut {
	@inlinable public func _withUrl<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Url_ref) throws -> R) throws -> R
	@inlinable public func _withUrlMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Url_mut) throws -> R) throws -> R
}
extension Ref: UrlRef where T == Url {
	@inlinable public func _withUrl<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Url_ref) throws -> R) throws -> R
}
extension RefMut: UrlRef, UrlRefMut where T == Url {
	@inlinable public func _withUrl<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Url_ref) throws -> R) throws -> R
	@inlinable public mutating func _withUrlMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Url_mut) throws -> R) throws -> R
}
extension UrlRef where Self: ~Copyable {}
extension UrlRefMut where Self: ~Copyable {}
extension Ref where T == Url {
	@inlinable public var description: Swift.String { get }
}
extension Ref where T == Url {
	@inlinable public var debugDescription: Swift.String { get }
}
extension Ref where T == Url {
	@inlinable public func clone() throws(CheckError) -> Url
}
public struct Url: ~Copyable, @unchecked Sendable {
	@inlinable public var description: Swift.String { get }
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Url
	@inlinable public static func == (a: borrowing Url, b: borrowing Url) -> Swift.Bool
	@inlinable public static func < (a: borrowing Url, b: borrowing Url) throws(CheckError) -> Swift.Bool
	@inlinable public static func <= (a: borrowing Url, b: borrowing Url) throws(CheckError) -> Swift.Bool
	@inlinable public static func > (a: borrowing Url, b: borrowing Url) throws(CheckError) -> Swift.Bool
	@inlinable public static func >= (a: borrowing Url, b: borrowing Url) throws(CheckError) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
	@inlinable public static func parse(_ input: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CallError<StringError>) -> Url
}
#if compiler(>=6.4)
extension Url: Hashable {}
#endif
public protocol JsonRef: ~Copyable {
	func _withJson<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Json_ref) throws -> R) throws -> R
}
public protocol JsonRefMut: JsonRef, ~Copyable {
	mutating func _withJsonMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Json_mut) throws -> R) throws -> R
}
extension Json: JsonRefMut {
	@inlinable public func _withJson<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Json_ref) throws -> R) throws -> R
	@inlinable public func _withJsonMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Json_mut) throws -> R) throws -> R
}
extension Ref: JsonRef where T == Json {
	@inlinable public func _withJson<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Json_ref) throws -> R) throws -> R
}
extension RefMut: JsonRef, JsonRefMut where T == Json {
	@inlinable public func _withJson<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Json_ref) throws -> R) throws -> R
	@inlinable public mutating func _withJsonMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Json_mut) throws -> R) throws -> R
}
extension JsonRef where Self: ~Copyable {}
extension JsonRefMut where Self: ~Copyable {}
extension JsonRef where Self: ~Copyable {
	@inlinable public func toText() throws(CheckError) -> Swift.String
}
public struct Json: ~Copyable, @unchecked Sendable {
	@inlinable public static func parse(_ input: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CallError<StringError>) -> Json
}
public final class Instant: @unchecked Sendable, CustomDebugStringConvertible, Hashable, Comparable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Instant
	@inlinable public static func == (a: Instant, b: Instant) -> Swift.Bool
	@inlinable public static func < (a: Instant, b: Instant) -> Swift.Bool
	@inlinable public static func <= (a: Instant, b: Instant) -> Swift.Bool
	@inlinable public static func > (a: Instant, b: Instant) -> Swift.Bool
	@inlinable public static func >= (a: Instant, b: Instant) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public protocol IoErrorRef: ~Copyable {
	func _withIoError<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_IoError_ref) throws -> R) throws -> R
}
public protocol IoErrorRefMut: IoErrorRef, ~Copyable {
	mutating func _withIoErrorMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_IoError_mut) throws -> R) throws -> R
}
extension IoError: IoErrorRefMut {
	@inlinable public func _withIoError<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_IoError_ref) throws -> R) throws -> R
	@inlinable public func _withIoErrorMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_IoError_mut) throws -> R) throws -> R
}
extension Ref: IoErrorRef where T == IoError {
	@inlinable public func _withIoError<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_IoError_ref) throws -> R) throws -> R
}
extension RefMut: IoErrorRef, IoErrorRefMut where T == IoError {
	@inlinable public func _withIoError<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_IoError_ref) throws -> R) throws -> R
	@inlinable public mutating func _withIoErrorMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_IoError_mut) throws -> R) throws -> R
}
extension IoErrorRef where Self: ~Copyable {}
extension IoErrorRefMut where Self: ~Copyable {}
extension Ref where T == IoError {
	@inlinable public var description: Swift.String { get }
}
extension Ref where T == IoError {
	@inlinable public var debugDescription: Swift.String { get }
}
extension IoErrorRef where Self: ~Copyable {
	@inlinable public func kind() throws(CheckError) -> IoErrorKind
}
extension IoErrorRef where Self: ~Copyable {
	@inlinable public func rawOsError() throws(CheckError) -> Swift.Int32?
}
public final class IoError: @unchecked Sendable, CustomStringConvertible, CustomDebugStringConvertible {
	@inlinable public var description: Swift.String { get }
	@inlinable public var debugDescription: Swift.String { get }
}
public struct StdNumParseIntError: ~Copyable, @unchecked Sendable {}
public struct TlsConfig: ~Copyable, @unchecked Sendable {
	@inlinable public func clone() throws(CheckError) -> TlsConfig
}
public struct TlsCert: ~Copyable, @unchecked Sendable {}
public struct TlsResolver: ~Copyable, @unchecked Sendable {
	@inlinable public func clone() throws(CheckError) -> TlsResolver
}
public struct TlsCodec: ~Copyable, @unchecked Sendable {}
public protocol SpawnedRef: ~Copyable {
	func _withSpawned<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Spawned_ref) throws -> R) throws -> R
}
public protocol SpawnedRefMut: SpawnedRef, ~Copyable {
	mutating func _withSpawnedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Spawned_mut) throws -> R) throws -> R
}
extension Spawned: SpawnedRefMut {
	@inlinable public func _withSpawned<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Spawned_ref) throws -> R) throws -> R
	@inlinable public func _withSpawnedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Spawned_mut) throws -> R) throws -> R
}
extension Ref: SpawnedRef where T == Spawned {
	@inlinable public func _withSpawned<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Spawned_ref) throws -> R) throws -> R
}
extension RefMut: SpawnedRef, SpawnedRefMut where T == Spawned {
	@inlinable public func _withSpawned<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Spawned_ref) throws -> R) throws -> R
	@inlinable public mutating func _withSpawnedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Spawned_mut) throws -> R) throws -> R
}
extension SpawnedRef where Self: ~Copyable {}
extension SpawnedRefMut where Self: ~Copyable {}
public struct Spawned: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ task: @escaping @Sendable () -> Swift.UInt32) throws(CheckError) -> Spawned
	@inlinable public consuming func join() throws(CheckError) -> Swift.UInt32
}
public protocol LogThreadRef: ~Copyable {
	func _withLogThread<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogThread_ref) throws -> R) throws -> R
}
public protocol LogThreadRefMut: LogThreadRef, ~Copyable {
	mutating func _withLogThreadMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogThread_mut) throws -> R) throws -> R
}
extension LogThread: LogThreadRefMut {
	@inlinable public func _withLogThread<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogThread_ref) throws -> R) throws -> R
	@inlinable public func _withLogThreadMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogThread_mut) throws -> R) throws -> R
}
extension Ref: LogThreadRef where T == LogThread {
	@inlinable public func _withLogThread<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogThread_ref) throws -> R) throws -> R
}
extension RefMut: LogThreadRef, LogThreadRefMut where T == LogThread {
	@inlinable public func _withLogThread<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogThread_ref) throws -> R) throws -> R
	@inlinable public mutating func _withLogThreadMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogThread_mut) throws -> R) throws -> R
}
extension LogThreadRef where Self: ~Copyable {}
extension LogThreadRefMut where Self: ~Copyable {}
public struct LogThread: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ log: any Log, _ line: Swift.String) throws(CheckError) -> LogThread
	@inlinable public consuming func join() throws(CheckError) -> Swift.Bool
}
public protocol LogKeeperRef: ~Copyable {
	func _withLogKeeper<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogKeeper_ref) throws -> R) throws -> R
}
public protocol LogKeeperRefMut: LogKeeperRef, ~Copyable {
	mutating func _withLogKeeperMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogKeeper_mut) throws -> R) throws -> R
}
extension LogKeeper: LogKeeperRefMut {
	@inlinable public func _withLogKeeper<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogKeeper_ref) throws -> R) throws -> R
	@inlinable public func _withLogKeeperMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogKeeper_mut) throws -> R) throws -> R
}
extension Ref: LogKeeperRef where T == LogKeeper {
	@inlinable public func _withLogKeeper<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogKeeper_ref) throws -> R) throws -> R
}
extension RefMut: LogKeeperRef, LogKeeperRefMut where T == LogKeeper {
	@inlinable public func _withLogKeeper<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogKeeper_ref) throws -> R) throws -> R
	@inlinable public mutating func _withLogKeeperMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_LogKeeper_mut) throws -> R) throws -> R
}
extension LogKeeperRef where Self: ~Copyable {}
extension LogKeeperRefMut where Self: ~Copyable {}
public struct LogKeeper: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ log: any Log) throws(CheckError) -> LogKeeper
}
public protocol PinnedRef: ~Copyable {
	func _withPinned<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinned_ref) throws -> R) throws -> R
}
public protocol PinnedRefMut: PinnedRef, ~Copyable {
	mutating func _withPinnedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinned_mut) throws -> R) throws -> R
}
extension Pinned: PinnedRefMut {
	@inlinable public func _withPinned<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinned_ref) throws -> R) throws -> R
	@inlinable public func _withPinnedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinned_mut) throws -> R) throws -> R
}
extension Ref: PinnedRef where T == Pinned {
	@inlinable public func _withPinned<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinned_ref) throws -> R) throws -> R
}
extension RefMut: PinnedRef, PinnedRefMut where T == Pinned {
	@inlinable public func _withPinned<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinned_ref) throws -> R) throws -> R
	@inlinable public mutating func _withPinnedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Pinned_mut) throws -> R) throws -> R
}
extension PinnedRef where Self: ~Copyable {}
extension PinnedRefMut where Self: ~Copyable {}
extension PinnedRef where Self: ~Copyable {
	@inlinable public func valueGet() throws(CheckError) -> Swift.UInt64
}
extension PinnedRefMut where Self: ~Copyable {
	@inlinable public mutating func valueSet(_ value: Swift.UInt64) throws(CheckError)
}
extension PinnedRef where Self: ~Copyable {
	@inlinable public func tally() throws(CheckError) -> Ref<Tally>
}
extension PinnedRef where Self: ~Copyable {
	@inlinable public func part() throws(CheckError) -> Ref<Part>
}
public struct Pinned: ~Copyable {
	@inlinable public static func new(_ value: Swift.UInt64) throws(CheckError) -> Pinned
}
public protocol GuardedRef: ~Copyable {
	func _withGuarded<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Guarded_ref) throws -> R) throws -> R
}
public protocol GuardedRefMut: GuardedRef, ~Copyable {
	mutating func _withGuardedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Guarded_mut) throws -> R) throws -> R
}
extension Guarded: GuardedRefMut {
	@inlinable public func _withGuarded<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Guarded_ref) throws -> R) throws -> R
	@inlinable public func _withGuardedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Guarded_mut) throws -> R) throws -> R
}
extension Ref: GuardedRef where T == Guarded {
	@inlinable public func _withGuarded<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Guarded_ref) throws -> R) throws -> R
}
extension RefMut: GuardedRef, GuardedRefMut where T == Guarded {
	@inlinable public func _withGuarded<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Guarded_ref) throws -> R) throws -> R
	@inlinable public mutating func _withGuardedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Guarded_mut) throws -> R) throws -> R
}
extension GuardedRef where Self: ~Copyable {}
extension GuardedRefMut where Self: ~Copyable {}
extension GuardedRef where Self: ~Copyable {
	@inlinable public func nGet() throws(CheckError) -> Swift.UInt64
}
extension GuardedRef where Self: ~Copyable {
	@inlinable public func onGet() throws(CheckError) -> Swift.Bool
}
extension GuardedRef where Self: ~Copyable {
	@inlinable public func count() throws(CheckError) -> Swift.UInt64
}
extension GuardedRef where Self: ~Copyable {
	@inlinable public func steps() throws(CheckError) -> Swift.UInt64
}
extension GuardedRef where Self: ~Copyable {
	@inlinable public func locals() throws(CheckError) -> Swift.UInt32
}
extension GuardedRef where Self: ~Copyable {
	@inlinable public func visit() throws(CheckError) -> Swift.UInt32
}
extension GuardedRef where Self: ~Copyable {
	@inlinable public func again() throws(CheckError) -> Plain
}
extension GuardedRef where Self: ~Copyable {
	@inlinable public func againIfOn() throws(CheckError) -> Plain?
}
extension GuardedRef where Self: ~Copyable {
	@inlinable public func fields() throws(CheckError) -> PlainFields
}
extension GuardedRef where Self: ~Copyable {
	@inlinable public func state() throws(CheckError) -> PlainState
}
extension GuardedRef where Self: ~Copyable {
	@inlinable public func beside(_ text: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> FixedArray2<Swift.UInt64>
}
public struct Guarded: ~Copyable, @unchecked Sendable {
	@inlinable public static func new(_ n: Swift.UInt64) throws(CheckError) -> Guarded
}
public protocol BarrierRef: ~Copyable {
	func _withBarrier<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Barrier_ref) throws -> R) throws -> R
}
public protocol BarrierRefMut: BarrierRef, ~Copyable {
	mutating func _withBarrierMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Barrier_mut) throws -> R) throws -> R
}
extension Barrier: BarrierRefMut {
	@inlinable public func _withBarrier<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Barrier_ref) throws -> R) throws -> R
	@inlinable public func _withBarrierMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Barrier_mut) throws -> R) throws -> R
}
extension Ref: BarrierRef where T == Barrier {
	@inlinable public func _withBarrier<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Barrier_ref) throws -> R) throws -> R
}
extension RefMut: BarrierRef, BarrierRefMut where T == Barrier {
	@inlinable public func _withBarrier<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Barrier_ref) throws -> R) throws -> R
	@inlinable public mutating func _withBarrierMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Barrier_mut) throws -> R) throws -> R
}
extension BarrierRef where Self: ~Copyable {}
extension BarrierRefMut where Self: ~Copyable {}
extension BarrierRef where Self: ~Copyable {
	@inlinable public func `open`() throws(CheckError)
}
public struct Barrier: ~Copyable, @unchecked Sendable {
	@inlinable public static func `default`() throws(CheckError) -> Barrier
	@inlinable public static func new() throws(CheckError) -> Barrier
}
public protocol HookedRef: ~Copyable {
	func _withHooked<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hooked_ref) throws -> R) throws -> R
}
public protocol HookedRefMut: HookedRef, ~Copyable {
	mutating func _withHookedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hooked_mut) throws -> R) throws -> R
}
extension Hooked: HookedRefMut {
	@inlinable public func _withHooked<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hooked_ref) throws -> R) throws -> R
	@inlinable public func _withHookedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hooked_mut) throws -> R) throws -> R
}
extension Ref: HookedRef where T == Hooked {
	@inlinable public func _withHooked<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hooked_ref) throws -> R) throws -> R
}
extension RefMut: HookedRef, HookedRefMut where T == Hooked {
	@inlinable public func _withHooked<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hooked_ref) throws -> R) throws -> R
	@inlinable public mutating func _withHookedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Hooked_mut) throws -> R) throws -> R
}
extension HookedRef where Self: ~Copyable {}
extension HookedRefMut where Self: ~Copyable {}
extension Ref where T == Hooked {
	@inlinable public var debugDescription: Swift.String { get }
}
extension HookedRef where Self: ~Copyable {
	@inlinable public func nGet() throws(CheckError) -> Swift.UInt64
}
extension HookedRefMut where Self: ~Copyable {
	@inlinable public mutating func nSet(_ value: Swift.UInt64) throws(CheckError)
}
extension HookedRef where Self: ~Copyable {
	@inlinable public func count() throws(CheckError) -> Swift.UInt64
}
public struct Hooked: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: borrowing Hooked, b: borrowing Hooked) -> Swift.Bool
	@inlinable public static func new(_ n: Swift.UInt64) throws(CheckError) -> Hooked
}
#if compiler(>=6.4)
extension Hooked: Equatable {}
#endif
public protocol ForgedRef: ~Copyable {
	func _withForged<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Forged_ref) throws -> R) throws -> R
}
public protocol ForgedRefMut: ForgedRef, ~Copyable {
	mutating func _withForgedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Forged_mut) throws -> R) throws -> R
}
extension Forged: ForgedRefMut {
	@inlinable public func _withForged<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Forged_ref) throws -> R) throws -> R
	@inlinable public func _withForgedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Forged_mut) throws -> R) throws -> R
}
extension Ref: ForgedRef where T == Forged {
	@inlinable public func _withForged<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Forged_ref) throws -> R) throws -> R
}
extension RefMut: ForgedRef, ForgedRefMut where T == Forged {
	@inlinable public func _withForged<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Forged_ref) throws -> R) throws -> R
	@inlinable public mutating func _withForgedMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Forged_mut) throws -> R) throws -> R
}
extension ForgedRef where Self: ~Copyable {}
extension ForgedRefMut where Self: ~Copyable {}
extension Ref where T == Forged {
	@inlinable public var debugDescription: Swift.String { get }
}
extension ForgedRef where Self: ~Copyable {
	@inlinable public func nGet() throws(CheckError) -> Swift.UInt64
}
extension ForgedRefMut where Self: ~Copyable {
	@inlinable public mutating func nSet(_ value: Swift.UInt64) throws(CheckError)
}
public struct Forged: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: borrowing Forged, b: borrowing Forged) -> Swift.Bool
	@inlinable public static func new(_ n: Swift.UInt64) throws(CheckError) -> Forged
}
#if compiler(>=6.4)
extension Forged: Equatable {}
#endif
public protocol PartRef: ~Copyable {
	func _withPart<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Part_ref) throws -> R) throws -> R
}
public protocol PartRefMut: PartRef, ~Copyable {
	mutating func _withPartMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Part_mut) throws -> R) throws -> R
}
extension Part: PartRefMut {
	@inlinable public func _withPart<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Part_ref) throws -> R) throws -> R
	@inlinable public func _withPartMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Part_mut) throws -> R) throws -> R
}
extension Ref: PartRef where T == Part {
	@inlinable public func _withPart<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Part_ref) throws -> R) throws -> R
}
extension RefMut: PartRef, PartRefMut where T == Part {
	@inlinable public func _withPart<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Part_ref) throws -> R) throws -> R
	@inlinable public mutating func _withPartMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Part_mut) throws -> R) throws -> R
}
extension PartRef where Self: ~Copyable {}
extension PartRefMut where Self: ~Copyable {}
extension Ref where T == Part {
	@inlinable public var debugDescription: Swift.String { get }
}
extension PartRef where Self: ~Copyable {
	@inlinable public func valueGet() throws(CheckError) -> Swift.UInt64
}
extension PartRefMut where Self: ~Copyable {
	@inlinable public mutating func valueSet(_ value: Swift.UInt64) throws(CheckError)
}
public struct Part: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public static func == (a: borrowing Part, b: borrowing Part) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
#if compiler(>=6.4)
extension Part: Hashable {}
#endif
public protocol TolledRef: ~Copyable {
	func _withTolled<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tolled_ref) throws -> R) throws -> R
}
public protocol TolledRefMut: TolledRef, ~Copyable {
	mutating func _withTolledMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tolled_mut) throws -> R) throws -> R
}
extension Tolled: TolledRefMut {
	@inlinable public func _withTolled<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tolled_ref) throws -> R) throws -> R
	@inlinable public func _withTolledMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tolled_mut) throws -> R) throws -> R
}
extension Ref: TolledRef where T == Tolled {
	@inlinable public func _withTolled<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tolled_ref) throws -> R) throws -> R
}
extension RefMut: TolledRef, TolledRefMut where T == Tolled {
	@inlinable public func _withTolled<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tolled_ref) throws -> R) throws -> R
	@inlinable public mutating func _withTolledMut<R: ~Copyable>(_ what: Swift.StaticString, _ body: (api_Tolled_mut) throws -> R) throws -> R
}
extension TolledRef where Self: ~Copyable {}
extension TolledRefMut where Self: ~Copyable {}
extension Ref where T == Tolled {
	@inlinable public var debugDescription: Swift.String { get }
}
extension Ref where T == Tolled {
	@inlinable public func clone() throws(CheckError) -> Tolled
}
extension TolledRef where Self: ~Copyable {
	@inlinable public func n() throws(CheckError) -> Swift.UInt64
}
extension TolledRef where Self: ~Copyable {
	@inlinable public func alone() throws(CheckError) -> UniqueFixedArray1<Tolled>
}
public struct Tolled: ~Copyable, @unchecked Sendable {
	@inlinable public var debugDescription: Swift.String { get }
	@inlinable public func clone() throws(CheckError) -> Tolled
	@inlinable public static func new(_ n: Swift.UInt64) throws(CheckError) -> Tolled
	@inlinable public static func rungs(_ rungs: borrowing Ref<RustValue_api_set_Rung>) throws(CheckError) -> Swift.UInt64
}
public protocol Log: Sendable {
	func log(_ level: Swift.UInt8, _ line: Swift.String) -> Swift.Bool
}
public protocol Sensor: Sendable {
	func read() -> Swift.UInt32
	func interface() -> Swift.UInt8
	func close()
}
public protocol Scan: Sendable {
	func scan(_ payload: Swift.Span<Swift.UInt8>, _ rest: Swift.Span<Swift.UInt8>?) -> Swift.UInt64
}
public protocol Beat: Sendable {
	func beat() -> Swift.UInt32
}
public protocol Turner: Sendable {
	func by() -> Swift.UInt64
	func once() -> Swift.UInt64
}
public protocol Undo: Sendable {
	func delete(_ n: Swift.UInt32) -> Swift.UInt32
	func free() -> Swift.UInt32
	func type() -> Swift.UInt8
}
public protocol Stretch: Sendable {
	func stretch() -> Swift.UInt
}
public protocol ClashSource: Sendable {
	func wait()
	func readByte() -> Swift.UInt8
}
public protocol ClashEraser: Sendable {
	func delete(_ new2: Swift.UInt8, _ new: Swift.UInt8) -> Swift.UInt8
	func delete() -> Swift.UInt8
}
public protocol ClashCount: Sendable {
	func next() -> Swift.UInt32
}
public struct BoundsU64Error: Swift.Error, CustomStringConvertible {
	public let error: BoundsU64
	@inlinable public init(error: BoundsU64)
	@inlinable public var description: Swift.String { get }
}
public struct StringError: Swift.Error, CustomStringConvertible {
	public let error: Swift.String
	@inlinable public init(error: Swift.String)
	@inlinable public var description: Swift.String { get }
}
public struct U32Error: Swift.Error, CustomStringConvertible {
	public let error: Swift.UInt32
	@inlinable public init(error: Swift.UInt32)
	@inlinable public var description: Swift.String { get }
}
public struct VecClashToneError: Swift.Error, CustomStringConvertible {
	public let error: [ClashTone]
	@inlinable public init(error: [ClashTone])
	@inlinable public var description: Swift.String { get }
}
extension ClashMalformed: Swift.Error {}
extension Error: Swift.Error {}
extension Fault: Swift.Error {}
extension IoError: Swift.Error {}
extension Refusal: Swift.Error {}
extension Stamp: Swift.Error {}
public let LIMIT: Swift.UInt64
public let FAR: Swift.Int64
#if arch(wasm32)
public let WASM_PAGE: Swift.UInt32
#endif
public let EOF: Swift.Int32
public let URL: Swift.UInt64
@available(*, deprecated, message: "pass a step to `Dial::turn`, whose `}` or `{` alone stays in the note") public let STEP: Swift.UInt64
#if arch(x86_64)
public let WORD: Swift.UInt
#endif
@inlinable public func hasText(_ note: Note) -> Swift.Bool
@inlinable public func marked(_ apiMarked: Mark) throws(CheckError) -> Swift.UInt64
@inlinable public func reading(_ n: Swift.UInt32) -> Reading?
@inlinable public func readingDebug(_ n: Swift.UInt32) -> Swift.String
@inlinable public func readingEcho(_ reading: Reading?) -> Reading?
@inlinable public func readingBump(_ reading: inout RefMut<RustValue_api_option_Reading>) throws(CheckError)
@inlinable nonisolated(nonsending) public func afterCounter(_ counter: borrowing some CounterRef & ~Copyable, _ first: @escaping @Sendable () async -> Void) async throws -> Swift.UInt64
@inlinable public func advance(_ stage: Stage) -> Stage
@inlinable public func namesSorted(_ named: consuming Tuple2<Counter, [Swift.UInt32: Swift.String]>) throws(CheckError) -> Tuple2<Counter, [(Swift.UInt32, Swift.String)]>
@inlinable public func namesListed(_ named: consuming Tuple2<Counter, [(Swift.UInt32, Swift.String)]>?) throws(CheckError) -> Tuple2<Counter, [(Swift.UInt32, Swift.String)]>?
@inlinable public func regroup(_ outer: consuming Tuple2<Counter, Tuple2<Counter, Swift.UInt32>>) throws(CheckError) -> Tuple3<Swift.UInt32, Tuple2<Swift.UInt32, Counter>, Counter>
@inlinable public func only(_ counter: consuming Counter) throws(CheckError) -> Counter
@inlinable public func widths(_ n: Swift.UInt64) -> (Swift.UInt8, Swift.Int16, Swift.UInt32, Swift.UInt64)
@inlinable public func divide(_ a: Swift.UInt64, _ b: Swift.UInt64) throws(Error) -> (Swift.UInt64, Swift.UInt64)
@inlinable public func corner(_ unit: Swift.Bool) throws(Error) -> (Swift.UInt32, Swift.UInt32)
@inlinable nonisolated(nonsending) public func cornerLater() async throws -> (Swift.UInt32, Swift.UInt32)
@inlinable public func spread(_ n: Swift.UInt64) -> (Swift.UInt8, Swift.Int16, Swift.UInt32, Swift.UInt64)?
@inlinable public func find(_ haystack: borrowing some View_api_bytes_arg & ~Copyable & ~Escapable, _ needle: borrowing some View_api_bytes_arg & ~Copyable & ~Escapable) throws(CheckError) -> (Swift.UInt, Swift.UInt)?
@inlinable public func rows(_ points: borrowing some View_api_slice_Point_arg & ~Copyable & ~Escapable) throws(CheckError) -> [(Swift.String, Shape, Point)]
@inlinable public func port(_ text: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CallError<StringError>) -> Swift.UInt16
@inlinable public func span(_ start: Swift.UInt32, _ end: Swift.UInt32) -> Swift.UInt32
@inlinable public func halves(_ span: borrowing some View_api_Span_arg & ~Copyable & ~Escapable) throws(CheckError) -> ((Swift.UInt32, Swift.UInt32), (Swift.UInt32, Swift.UInt32))
@inlinable public func doubled(_ value: Swift.UInt32??) -> Swift.UInt32??
@inlinable public func title(_ formal: Swift.Bool) -> Swift.String?
@inlinable public func named(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.String?
@inlinable public func lentBack(_ value: borrowing Ref<RustValue_api_tuple_vec_u8>) throws(CheckError) -> Ref<RustValue_api_tuple_vec_u8>
@inlinable public func boxedTuple(_ bytes: Bytes) -> Bytes
@inlinable public func swapped(_ pair: (Swift.String, Swift.UInt32)) -> (Swift.UInt32, Swift.String)
@inlinable public func lasting(_ draft: borrowing Draft) throws(CheckError) -> Swift.Bool
@inlinable public func stored(_ receipt: consuming Receipt) throws(CheckError) -> Swift.UInt32
@inlinable public func tallied(_ receipt: consuming Receipt) throws(CheckError) -> Swift.UInt32
@inlinable public func summedUpReceipt(_ totaled: consuming Receipt) throws(CheckError) -> Swift.UInt32
@inlinable public func erased(_ receipt: consuming Receipt) throws(CheckError) -> Swift.UInt32
@inlinable public func longer(_ a: consuming Name, _ b: borrowing some NameRef & ~Copyable) throws(CheckError) -> Name
@inlinable public func unnamed() -> Name
@inlinable public func total(_ range: RangeU64) -> Swift.UInt64
@inlinable public func reach(_ start: Swift.UInt32, _ end: Swift.UInt32) -> Swift.UInt32
@inlinable public func scaled(_ v: U128, _ by: Swift.UInt64) -> U128?
@inlinable public func pair() -> Batch2
@inlinable public func drain4(_ batch: inout some BatchRefMut & ~Copyable) throws(CheckError) -> Swift.UInt64
@inlinable public func drain2(_ batch: inout some Batch2RefMut & ~Copyable) throws(CheckError) -> Swift.UInt64
@inlinable public func capacities44(_ a: borrowing some BatchRef & ~Copyable, _ b: borrowing some BatchRef & ~Copyable) throws(CheckError) -> Swift.UInt
@inlinable public func capacities42(_ a: borrowing some BatchRef & ~Copyable, _ b: borrowing some Batch2Ref & ~Copyable) throws(CheckError) -> Swift.UInt
@inlinable public func capacities24(_ a: borrowing some Batch2Ref & ~Copyable, _ b: borrowing some BatchRef & ~Copyable) throws(CheckError) -> Swift.UInt
@inlinable public func capacities22(_ a: borrowing some Batch2Ref & ~Copyable, _ b: borrowing some Batch2Ref & ~Copyable) throws(CheckError) -> Swift.UInt
@inlinable nonisolated(nonsending) public func fill4(_ batch: inout some BatchRefMut & ~Copyable, _ v: Swift.UInt32) async throws -> [Swift.UInt32]
@inlinable nonisolated(nonsending) public func fill2(_ batch: inout some Batch2RefMut & ~Copyable, _ v: Swift.UInt32) async throws -> [Swift.UInt32]
@inlinable public func widen(_ range: RangeU64, _ by: Swift.UInt64) -> RangeU64
@inlinable public func indices(_ len: Swift.UInt) -> RangeUsize
@inlinable public func beyond(_ n: Swift.Int) -> BoundIsize
@inlinable public func count(_ range: BoundsU64) -> Swift.UInt
@inlinable public func end(_ limit: Swift.UInt64) -> BoundU64
@inlinable public func ends(_ limit: Swift.UInt64) -> (BoundU64, BoundU64)
@inlinable public func below(_ n: Swift.UInt64, _ limit: Swift.UInt64) throws(BoundsU64Error) -> Swift.UInt64
@inlinable nonisolated(nonsending) public func drive(_ start: Moment, _ poll: @escaping @Sendable (Moment, borrowing Waiter) throws -> Moment?) async throws -> Swift.String
@inlinable public func made(_ n: Swift.UInt32, _ make: @Sendable (Swift.UInt32) -> Swift.String) -> Swift.String
@inlinable public func tickets(_ entries: [(Swift.String, Ticket)]) -> [(Swift.String, Ticket)]
@inlinable public func reissue(_ ticket: Ticket, _ swap: @Sendable (Ticket) -> Ticket) -> Ticket
@inlinable public func reissueLent(_ ticket: Ticket, _ swap: @Sendable (Ticket) -> Ticket) -> Ticket
@inlinable public func seat(_ mark: Mark, _ row: Swift.UInt32) throws(CheckError) -> Seat
@inlinable public func admit(_ entry: consuming Tuple4<Counter, Mark, Seat, Choice>) throws(CheckError) -> Swift.UInt64
@inlinable public func choose(_ choice: Choice) throws(CheckError) -> Swift.UInt64
@inlinable public func heft(_ marked: (Mark, Bytes), _ lent: borrowing Ref<Parcel>, _ moved: consuming Tuple2<Counter, Bytes>) throws(CheckError) -> Swift.UInt64
@inlinable public func spend(_ e: consuming Counter, _ it: consuming Counter) throws(CallError<StringError>) -> Swift.UInt64
@inlinable public func isKept(_ status: Status) -> Swift.Bool
@inlinable public func attempt(_ check: @Sendable () throws -> Void) throws(StringError)
@inlinable public func tail(_ file: inout some SeekableReader, _ len: Swift.UInt64) throws(IoError) -> (Bytes, Swift.UInt64)
@inlinable public func seekTo(_ file: inout some SeekableReader, _ at: Swift.UInt64) throws(IoError) -> Swift.UInt64
@inlinable nonisolated(nonsending) public func halved(_ n: Swift.UInt32) async throws -> Swift.UInt32?
@inlinable nonisolated(nonsending) public func yielded(_ value: Swift.UInt32) async throws -> Swift.UInt32
@inlinable nonisolated(nonsending) public func after(_ first: @escaping @Sendable () async -> Void, _ value: Swift.UInt32) async throws -> Swift.UInt32
@inlinable nonisolated(nonsending) public func awaited<T: Sendable>(_ future: @escaping @Sendable () async throws -> T) async throws -> T
@inlinable nonisolated(nonsending) public func awaitedSend<T: Sendable>(_ future: @escaping @Sendable () async throws -> T) async throws -> T
@inlinable nonisolated(nonsending) public func widened(_ future: @escaping @Sendable () async -> Swift.UInt32) async throws -> Swift.UInt64
@inlinable nonisolated(nonsending) public func quoted(_ future: @escaping @Sendable () async -> Swift.String) async throws -> Swift.String
@inlinable nonisolated(nonsending) public func located(_ future: @escaping @Sendable () async -> Label) async throws -> Swift.String
@inlinable nonisolated(nonsending) public func adopted(_ future: @escaping @Sendable () async -> Counter) async throws -> Swift.String
@inlinable nonisolated(nonsending) public func placed(_ future: @escaping @Sendable () async throws(Error) -> Point) async throws -> Swift.String
@inlinable nonisolated(nonsending) public func verified(_ future: @escaping @Sendable () async throws(Error) -> Void) async throws -> Swift.UInt32
@inlinable nonisolated(nonsending) public func framed(_ future: @escaping @Sendable () async -> Bytes) async throws -> Swift.String
@inlinable nonisolated(nonsending) public func chunked(_ future: @escaping @Sendable () async -> Bytes) async throws -> Swift.String
@inlinable nonisolated(nonsending) public func spanned(_ future: @escaping @Sendable () async -> RangeU32) async throws -> Swift.String
@inlinable nonisolated(nonsending) public func gauged(_ future: @escaping @Sendable () async -> NeedleF32) async throws -> Swift.String
@inlinable nonisolated(nonsending) public func started<T: Sendable>(_ future: @escaping @Sendable () async throws -> T) async throws -> T
@inlinable public func starts() -> Swift.UInt32
@inlinable nonisolated(nonsending) public func labeled<T: Sendable>(_ label: borrowing Ref<RustStr>, _ future: @escaping @Sendable () async throws -> T) async throws -> T
@inlinable nonisolated(nonsending) public func both<T: Sendable>(_ first: @escaping @Sendable () async throws -> any Sendable, _ second: @escaping @Sendable () async throws -> T) async throws -> T
@inlinable nonisolated(nonsending) public func consume(_ future: @escaping @Sendable () async -> Void) async throws -> Swift.UInt32
@inlinable nonisolated(nonsending) public func within<T: Sendable>(_ polls: Swift.UInt32, _ future: @escaping @Sendable () async throws -> T) async throws -> T
@inlinable nonisolated(nonsending) public func withinAt<T: Sendable>(_ now: Stamp, _ deadline: Stamp, _ future: @escaping @Sendable () async throws -> T) async throws -> T
@inlinable public func past(_ at: Stamp, _ deadline: Stamp) throws(Stamp) -> Stamp
@inlinable public func odd(_ n: Swift.UInt32) throws(U32Error) -> Swift.UInt32
@inlinable public func momentAt(_ ticks: Swift.UInt64, _ rate: Swift.UInt64) throws(StringError) -> Moment
@inlinable public func stampAt(_ millis: Swift.UInt64) throws(StringError) -> Stamp
@inlinable public func shifted(_ moment: Moment, _ shift: @Sendable (Moment) -> Moment) -> Moment
@inlinable public func jvmSum(_ field: JvmField, _ method: JvmStatic, _ opt: OptIn) -> Swift.UInt32
@inlinable public func clockedAfter(_ clocked: Clocked, _ ticks: Swift.UInt64) -> Clocked
@inlinable public func emit(_ log: any Log, _ lines: Bytes) -> Swift.UInt32
@inlinable public func sensed(_ sensor: any Sensor) -> Swift.UInt32
@inlinable nonisolated(nonsending) public func counted(_ n: Swift.UInt32, _ count: @Sendable (Swift.UInt32) -> Void) async throws -> Swift.UInt32
@inlinable public func filter(_ lines: Bytes, _ keep: @Sendable (Swift.UInt8, Swift.String) -> Swift.Bool) -> Swift.UInt32
@inlinable nonisolated(nonsending) public func logLater(_ log: any Log) async throws -> Swift.Bool
@inlinable public func logCounts(_ log: any Log, _ level: Swift.UInt8, _ counter: borrowing some CounterRef & ~Copyable, _ more: consuming UniqueArray<Counter>) throws(CheckError) -> Swift.UInt32
@inlinable public func onFirstThread() -> Swift.Bool
@inlinable public func localsDropped() -> Swift.UInt32
@inlinable public func badgesOnOwnThread(_ badges: [Badged]) throws(CheckError) -> Swift.Bool
@inlinable public func badgesHeld(_ badges: [Badged]?) throws(CheckError) -> Swift.UInt32?
@inlinable public func badgedFill(_ slot: inout Badged?) throws(CheckError) -> Swift.Bool
@inlinable public func localByBadges(_ badges: [Badged]) throws(CheckError) -> Local
@inlinable public func localByBadging(_ badging: Badging) throws(CheckError) -> Local
@inlinable public func localByMaybe(_ maybe: MaybeBadged) throws(CheckError) -> Local
@inlinable public func localByPair(_ pair: (Swift.UInt32, Badge?)) throws(CheckError) -> Local
@inlinable public func fudgedSlice() throws(CheckError) -> Ref<RustValue_api_slice_Fudged>
@inlinable public func localOrNew() throws(CheckError) -> Local
@inlinable public func localOrNew(local: borrowing Local) throws(CheckError) -> Local
@inlinable nonisolated(nonsending) public func localOrNewLater() async throws -> Local
@inlinable nonisolated(nonsending) public func localOrNewLater(local: borrowing Local) async throws -> Local
@inlinable public func bumpEither(_ second: borrowing some LocalRef & ~Copyable) throws(CheckError) -> Swift.UInt32
@inlinable public func bumpEither(first: borrowing Local, _ second: borrowing some LocalRef & ~Copyable) throws(CheckError) -> Swift.UInt32
@inlinable public func withLocal(_ f: @Sendable (borrowing Local) -> Swift.UInt32) -> Swift.UInt32
@inlinable public func withMark(_ mark: Swift.UInt32, _ f: @Sendable () -> Swift.UInt32) -> Swift.UInt32
@inlinable public func threadMark() -> Swift.UInt32
@inlinable nonisolated(nonsending) public func withLocalLater(_ f: @escaping @Sendable (borrowing Local) -> Swift.UInt32) async throws -> Swift.UInt32
@inlinable nonisolated(nonsending) public func localAfter() async throws -> Local
@inlinable nonisolated(nonsending) public func localLater(_ n: Swift.UInt32) async throws -> Swift.UInt32
@inlinable nonisolated(nonsending) public func foundLater(_ n: Swift.UInt32) async throws -> Swift.UInt32
@inlinable nonisolated(nonsending) public func pollTripled(_ n: Swift.UInt32) async throws -> Swift.UInt32
@inlinable public func watch(_ gauge: borrowing some GaugeRef & ~Copyable, _ watch: @Sendable (borrowing Gauge) -> Swift.UInt64) throws(CheckError) -> Swift.UInt64
@inlinable public func tokenBytes(_ id: Swift.UInt32, _ len: Swift.UInt32) -> Bytes
@inlinable public func tokenSlice(_ id: Swift.UInt32, _ len: Swift.UInt32, _ of: Swift.UInt32) -> Bytes
@inlinable public func byteFields(_ full: Swift.Bool) -> ByteFields
@inlinable public func checkFields(_ value: ByteFields, _ borrowed: borrowing some View_api_ByteFields_arg & ~Copyable & ~Escapable, _ batch: [ByteFields], _ slice: borrowing some View_api_slice_ByteFields_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.UInt
@inlinable public func readField(_ read: @Sendable (Bytes, Option<Bytes>?) -> Swift.UInt) -> Swift.UInt
@inlinable public func callPacket(_ make: @Sendable () -> Packet) -> Swift.UInt
@inlinable public func callParcel(_ make: @Sendable () -> Parcel) -> Swift.UInt64
@inlinable public func callBatch(_ make: @escaping @Sendable (Swift.UInt32) throws -> PacketBatch?) -> Swift.UInt
@inlinable nonisolated(nonsending) public func returnPacket(_ make: @escaping @Sendable () async -> Packet) async throws -> Swift.UInt
@inlinable public func nextPacket(_ packet: Packet) -> Packet
@inlinable public func fingerprint(_ hex: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CallError<StringError>) -> ArrayU8x4
@inlinable public func dropped() -> Swift.UInt32
@inlinable public func bumpBoth(_ a: borrowing some TallyRef & ~Copyable, _ b: borrowing some TallyRef & ~Copyable) throws(CheckError) -> Swift.UInt32
@inlinable public func offset(_ by: @Sendable () -> Swift.UInt32, _ byData: Swift.UInt32) -> Swift.UInt32
@inlinable public func shift(_ by: @Sendable () -> Swift.UInt32, _ cBy: Swift.UInt32) -> Swift.UInt32
@inlinable public func walk(_ steps: Swift.UInt64, _ visit: @Sendable (borrowing Cursor) -> Swift.UInt64) -> Swift.UInt64
@inlinable public func each(_ steps: Swift.UInt32, _ visit: @Sendable (Swift.UInt32) -> Void) -> Swift.UInt32
@inlinable public func peek(_ tally: borrowing some TallyRef & ~Copyable, _ peek: @Sendable (borrowing Tally) -> Swift.UInt32) throws(CheckError) -> Swift.UInt32
@inlinable public func len(_ payload: borrowing some View_api_bytes_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.UInt
@inlinable public func hex(_ payload: Bytes) -> Swift.String
@inlinable public func timedHex(_ payload: Bytes) -> Swift.String
@inlinable public func sampleHex(_ sample: borrowing some View_api_bytes_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.String
@inlinable public func queuedHex(_ queued: Bytes) -> Swift.String
@inlinable public func tickName(_ tick: Label) -> Swift.String
@inlinable public func rootedName(_ rooted: Label) -> Swift.String
@inlinable public func storedText(_ stored: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.String
@inlinable public func layerName(_ layer: Label) -> Swift.String
@inlinable public func greet(_ name: Swift.String, _ shape: Shape) -> Swift.String
@inlinable public func describe(_ event: borrowing Ref<Event>) throws(CheckError) -> Swift.String
@inlinable public func tag(_ size: Size, _ tag: Swift.UInt8) -> PairSizeU8
@inlinable public func cross(_ left: LeftRightU8, _ right: RightLeftU8) -> Swift.UInt8
@inlinable public func keptPoint(_ from: Point) -> Swift.UInt64
@inlinable public func keptCounter(_ from: consuming Counter) throws(CheckError) -> Swift.UInt64
@inlinable public func keptSize(_ from: Size) -> Swift.UInt64
@inlinable public func keptWrapU32(_ from: WrapU32) -> Swift.UInt64
@inlinable public func keptPolarPoint(_ from: PolarPoint) -> Swift.UInt64
@inlinable public func keepPoint(_ kept: Point) -> Swift.Int32
@inlinable public func keptOrPoint(_ kept: Point?) -> Swift.Int32
@inlinable public func keeperPoint(_ keeper: Point) -> Swift.Int32
@inlinable public var BOXED: BoxedU16 { get }
@inlinable public func keeps(_ log: any Log) -> BoxedU8
@inlinable public func weighPoint(_ from: Point) -> Swift.UInt32
@inlinable public func applyNonZeroU16(_ pair: PairNonZeroU16, _ f: @Sendable (NonZero<Swift.UInt16>) -> Swift.UInt32) -> Swift.UInt32
@inlinable public func applyU32(_ pair: PairU32, _ f: @Sendable (Swift.UInt32) -> Swift.UInt32) -> Swift.UInt32
@inlinable public func reportNonZeroU16(_ pair: PairNonZeroU16, _ log: any Log) -> Swift.UInt32
@inlinable public func reportU32(_ pair: PairU32, _ log: any Log) -> Swift.UInt32
@inlinable public func tallyLogCount(_ log: any Log) -> Swift.UInt32
@inlinable public func wind(_ whole: PolarTurn, _ part: Polar_Turn) -> Swift.UInt32
@inlinable public func area(_ size: Size) -> Swift.UInt64
@inlinable public func seedsPointPoint(_ from: Point) -> Swift.UInt64
@inlinable public func seedsPointCounter(_ from: borrowing some CounterRef & ~Copyable) throws(CheckError) -> Swift.UInt64
@inlinable public func seedsPointSize(_ from: Size) -> Swift.UInt64
@inlinable public func seedsPointWrapU32(_ from: WrapU32) -> Swift.UInt64
@inlinable public func seedsPointPolarPoint(_ from: PolarPoint) -> Swift.UInt64
@inlinable public func seedsCounterPoint(_ from: Point) -> Swift.UInt64
@inlinable public func seedsCounterCounter(_ from: borrowing some CounterRef & ~Copyable) throws(CheckError) -> Swift.UInt64
@inlinable public func seedsCounterSize(_ from: Size) -> Swift.UInt64
@inlinable public func seedsCounterWrapU32(_ from: WrapU32) -> Swift.UInt64
@inlinable public func seedsCounterPolarPoint(_ from: PolarPoint) -> Swift.UInt64
@inlinable public func grow(_ area: borrowing some AreaRef & ~Copyable, _ by: Swift.UInt32) throws(CheckError) -> Area
@inlinable public func wide(_ value: Swift.UInt32) -> SlotU32
@inlinable public func host(_ url: borrowing some UrlRef & ~Copyable) throws(CheckError) -> Swift.String?
@inlinable public func resolve(_ base: consuming Url, _ path: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CallError<StringError>) -> Url
@inlinable public func ports(_ addrs: [SocketAddr]) -> [Swift.UInt16]
@inlinable public func doubledTtl(_ ttl: RustDuration) -> RustDuration
@inlinable public func file(_ dir: PathBuf, _ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> PathBuf
@inlinable public func stray() -> PathBuf
@inlinable public func visitStray(_ visit: @Sendable (PathBuf) -> Void)
@inlinable public func nextChar(_ c: Swift.Unicode.Scalar) -> Swift.Unicode.Scalar?
@inlinable public func extended(_ duration: RustDuration, _ by: RustDuration) -> RustDuration?
@inlinable public func parents(_ paths: [PathBuf]) -> [PathBuf?]
@inlinable public func words(_ text: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> [Swift.String]
@inlinable public func sentence(_ words: [Swift.String]?) -> Swift.String
@inlinable public func putNumber(_ value: Swift.UInt32, _ buf: inout Bytes)
@inlinable public func secondLater(_ w235: RustDuration) -> RustDuration
@inlinable public func digit(_ r: inout Bytes) throws(Error) -> Swift.UInt8
@inlinable public func pushCounted(_ entry: inout RefMut<RustValue_api_tuple_vec_u8_u32>, _ byte: Swift.UInt8) throws(CheckError) -> Swift.UInt32
@inlinable public func nudge(_ point: inout RefMut<Point>, _ by: Swift.Int32) throws(CheckError)
@inlinable public func nudgeBy(_ point: inout RefMut<Point>, _ refusal: borrowing some RefusalRef & ~Copyable) throws(CheckError)
@inlinable public func secure(_ alpn: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> TlsConfig
@inlinable public func alpn(_ config: consuming TlsConfig) throws(CheckError) -> Swift.String
@inlinable public func alpnLent(_ config: borrowing TlsConfig) throws(CheckError) -> Swift.String
@inlinable public func certify(_ der: borrowing some View_api_bytes_arg & ~Copyable & ~Escapable) throws(CheckError) -> TlsCert
@inlinable nonisolated(nonsending) public func byteLen(_ bytes: borrowing Ref<RustSliceU8>) async throws -> Swift.UInt
@inlinable public func certLen(_ cert: borrowing TlsCert) throws(CheckError) -> Swift.UInt
@inlinable public func certDer(_ cert: consuming TlsCert) throws(CheckError) -> Bytes
@inlinable public func chainLen(_ chain: consuming UniqueArray<TlsCert>) throws(CheckError) -> Swift.UInt
@inlinable public func verify(_ cert: borrowing TlsCert) throws(CallError<StringError>) -> Swift.UInt32
@inlinable public func parseCert(_ text: borrowing Ref<RustStr>) throws(CallError<StringError>) -> Swift.UInt32
@inlinable nonisolated(nonsending) public func parseLater(_ text: borrowing Ref<RustStr>) async throws -> Swift.UInt32
@inlinable public func resolver(_ name: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> TlsResolver
@inlinable public func resolved(_ resolver: consuming TlsResolver) throws(CheckError) -> Swift.String
@inlinable public func failure(_ message: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> IoError
@inlinable public func failureMessage(_ error: borrowing some IoErrorRef & ~Copyable) throws(CheckError) -> Swift.String
@inlinable public func failureKind(_ error: IoError) throws(CheckError) -> Swift.String
@inlinable public func failureCode(_ error: IoError) throws(CheckError) -> Swift.Int32?
@inlinable public func attemptIo(_ code: Swift.Int32, _ message: borrowing some View_api_str_arg & ~Copyable & ~Escapable, _ invalid: Swift.Bool) throws(CallError<IoError>) -> Swift.UInt32
@inlinable public func attemptFuturesIo(_ code: Swift.Int32) throws(IoError) -> Swift.UInt32
@inlinable public func unparsed(_ text: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> StdNumParseIntError
@inlinable public func unparsedMessage(_ error: borrowing StdNumParseIntError) throws(CheckError) -> Swift.String
@inlinable public func unparsedKind(_ error: consuming StdNumParseIntError) throws(CheckError) -> Swift.String
@inlinable public func sumAll(_ items: [Swift.UInt32]) -> Swift.UInt32
@inlinable public func heavierCounter(_ a: borrowing some CounterRef & ~Copyable, _ b: borrowing some CounterRef & ~Copyable) throws(CheckError) -> Ref<Counter>
@inlinable public func weighAllCounter(_ items: consuming UniqueArray<Counter>) throws(CheckError) -> Swift.UInt64
@inlinable public func offeredLen(_ alpns: [Bytes]) -> Swift.UInt
@inlinable public func joinWords(_ words: [Swift.String]) -> Swift.String
@inlinable public func resume(_ alpn: borrowing some View_api_str_arg & ~Copyable & ~Escapable, _ seconds: Swift.UInt32) throws(CallError<StringError>) -> TlsSession
@inlinable public func either(_ text: Swift.String?) -> Swift.UInt
@inlinable nonisolated(nonsending) public func eitherLater(_ text: Swift.String?) async throws -> Swift.UInt
@inlinable public func prefixed(_ payload: borrowing some View_api_bytes_arg & ~Copyable & ~Escapable, _ prefix: borrowing Swift.Span<Swift.UInt8>?) throws(CheckError) -> Bytes
@inlinable public func sumLists(_ a: [Swift.Int32], _ b: borrowing Swift.Span<Swift.Int32>?, _ c: [Swift.Int32]?) -> Swift.Int32
@inlinable public func coordinates(_ point: Point?) -> Swift.Int32
@inlinable public func chunks(_ bytes: borrowing some View_api_bytes_arg & ~Copyable & ~Escapable, _ size: Swift.UInt) throws(CheckError) -> [Bytes]
@inlinable public func counters(_ names: [Swift.String]) -> UniqueArray<Counter>
@inlinable public func worth(_ some: consuming UniqueArray<Counter>?, _ boxed: consuming UniqueArray<Counter>) throws(CheckError) -> Swift.UInt64
@inlinable public func heldCount(_ held: consuming Counter?) throws(CheckError) -> Swift.UInt64?
@inlinable public func boxedCounter(_ name: Swift.String?) -> Counter?
@inlinable public func boxedName(_ boxed: consuming Counter?) throws(CheckError) -> Swift.String?
@inlinable public func less(_ value: Swift.UInt32, _ value2: Swift.UInt32) -> Swift.UInt32
@inlinable public func sums(_ rows: [[Swift.UInt32]]) -> [Swift.UInt32]
@inlinable public func least(_ sets: [[Swift.UInt32]]) -> [[Swift.UInt32]]
@inlinable public func splitLast(_ items: [Swift.Int32]) -> ([Swift.Int32], Swift.UInt32)
@inlinable public func sumU32(_ items: borrowing some View_api_slice_u32_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.UInt64
@inlinable public func doubledI64(_ items: borrowing some View_api_slice_i64_arg & ~Copyable & ~Escapable) throws(CheckError) -> [Swift.Int64]
@inlinable public func visitChunks(_ payload: borrowing some View_api_bytes_arg & ~Copyable & ~Escapable, _ size: Swift.UInt, _ visit: @Sendable (Swift.Span<Swift.UInt8>?) -> Swift.UInt64) throws(CheckError) -> [Swift.UInt64]
@inlinable public func scanned(_ scan: any Scan, _ payload: Bytes) -> Swift.UInt64
@inlinable public func boxedFloats(_ items: [Swift.Double]) -> [Swift.Double]
@inlinable public func summed(_ points: [Point]) -> Point
@inlinable public func breadth(_ limits: LimitsDuration) -> RustDuration
@inlinable public func byteLimits(_ low: Bytes, _ high: Bytes) -> LimitsBytes
@inlinable public func joined(_ parts: borrowing some View_api_slice_bytes_arg & ~Copyable & ~Escapable) throws(CheckError) -> Bytes
@inlinable public func firstOf(_ items: borrowing Ref<RustValue_api_slice_string>) throws(CheckError) -> Ref<RustValue_api_string>?
@inlinable public func readLen(_ reader: borrowing some View_api_bytes_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.UInt64
@inlinable public func longest(_ words: [Swift.String]) -> Swift.UInt
@inlinable public func encode(_ value: borrowing some JsonRef & ~Copyable) throws(CheckError) -> Swift.String
@inlinable public func tagged(_ doc: consuming Json, _ tag: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Json
@inlinable public func entries(_ entries: consuming UniqueArray<Tuple2<Swift.String, Json>>, _ tag: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> UniqueArray<Tuple2<Swift.String, Json>>
@inlinable public func sections(_ entries: consuming UniqueArray<Tuple2<Swift.String, Json>>) throws(CheckError) -> UniqueArray<Tuple2<Swift.String, Json>>
@inlinable public func now() -> Instant
@inlinable public func later(_ at: Instant, _ by: RustDuration) throws(CheckError) -> Instant
@inlinable public func since(_ later: Instant, _ earlier: Instant) throws(CheckError) -> RustDuration
@inlinable public func hasInstant(_ at: Instant?) throws(CheckError) -> Swift.Bool
@inlinable public func louder(_ filter: Level?) -> Level?
@inlinable public func spell(_ filter: Level?) -> Swift.String
@inlinable public var GREETINGS: [Swift.String] { get }
@inlinable public var PRIMES: FixedArray3<Swift.UInt32> { get }
@inlinable public func numbered(_ names: [Swift.String]) -> UniqueArray<Counter>
@inlinable public func nexts(_ v4: SocketAddrV4, _ v6: SocketAddrV6) -> (SocketAddrV4, SocketAddrV6)
@inlinable public func nextIps(_ v4: Ipv4Addr, _ v6: Ipv6Addr) -> (Ipv4Addr, Ipv6Addr)
@inlinable public func flip(_ ip: IpAddr) -> IpAddr
@inlinable public func reasons(_ pairs: consuming UniqueArray<Tuple2<Counter, Refusal>>, _ last: consuming Tuple2<Counter, Refusal>?) throws(CheckError) -> Swift.String
@inlinable public func excuse(_ note: Bytes, _ entry: (Bytes, Refusal)) throws(CheckError) -> Swift.UInt
@inlinable public func relay(_ log: any Log, _ refusals: [Refusal]) throws(CheckError) -> Swift.UInt32
@inlinable public func refuse(_ reason: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CallError<Refusal>) -> Swift.UInt32
@inlinable public func jam(_ n: Swift.UInt32) throws(Fault) -> Swift.UInt32
@inlinable public func platform() -> Platform
@inlinable public func pointerBits(_ platform: Platform) -> Swift.UInt32
@inlinable public func sameLabelled(_ labelled: Labelled) -> Labelled
@inlinable public func placement() -> Placement
@inlinable public func isFamily(_ family: Family) -> Swift.Bool
@inlinable public func wasmOnly() throws(CheckError) -> Swift.UInt32
@inlinable public func wasmTake(_ counter: consuming Counter) throws(CallError<Error>) -> Swift.UInt64
@inlinable public func wasmLog(_ log: any Log) throws(CheckError)
@inlinable public func boothCount(_ booth: Booth) throws(CheckError) -> Swift.UInt64
@inlinable public func page() throws(CheckError) -> Page
@inlinable public func beats(_ beat: any Beat) throws(CheckError) -> Swift.UInt32
@inlinable public func paired(_ f: @Sendable () -> Swift.UInt8, _ fUnwind: @Sendable () -> Swift.UInt8) -> Swift.UInt8
@inlinable public func same(_ a: Swift.Double, _ b: Swift.Double) -> Swift.Int32
@inlinable public func errno() -> Swift.Int32
@inlinable public func assert(_ holds: Swift.Bool) -> Swift.Bool
@inlinable public func offsetof(_ field: Swift.UInt8) -> Swift.UInt8
@inlinable public func returnValues(_ point: inout RefMut<Point>, _ fail: Swift.Bool) throws(CallError<Error>) -> (Swift.String, (Swift.UInt8, Swift.Int16, Swift.UInt32, Swift.UInt64)?, [Bytes])
@inlinable public func returnMoved(_ counter: consuming Counter, _ fail: Swift.Bool) throws(CallError<Error>) -> Counter
@inlinable public func nonZeros() -> NonZeros
@inlinable public func describeNonZeros(_ nonZeros: NonZeros) -> Swift.String
@inlinable public func nextHop(_ hop: NonZero<Swift.UInt64>?) -> NonZero<Swift.UInt64>?
@inlinable public func fartherHop(_ hops: PairNonZeroU16) -> NonZero<Swift.UInt16>
@inlinable public func wexitstatus(_ status: Swift.Int32) -> Swift.Int32
@inlinable public func sameDuration(_ v: RustDuration) -> RustDuration
@inlinable public func sameU64(_ v: Swift.UInt64) -> Swift.UInt64
@inlinable public func sameUsize(_ v: Swift.UInt) -> Swift.UInt
@inlinable public func sameIsize(_ v: Swift.Int) -> Swift.Int
@inlinable public func sameU128(_ v: U128) -> U128
@inlinable public func sameChar(_ v: Swift.Unicode.Scalar) -> Swift.Unicode.Scalar
@inlinable public func sameString(_ v: Swift.String) -> Swift.String
@inlinable public func samePath(_ v: PathBuf) -> PathBuf
@inlinable public func sameSocketAddr(_ v: SocketAddr) -> SocketAddr
@inlinable public func sameSocketAddrV4(_ v: SocketAddrV4) -> SocketAddrV4
@inlinable public func sameSocketAddrV6(_ v: SocketAddrV6) -> SocketAddrV6
@inlinable public func sameIpAddr(_ v: IpAddr) -> IpAddr
@inlinable public func unescaped(_ text: borrowing Ref<RustStr>) throws(CheckError) -> Swift.String
@inlinable nonisolated(nonsending) public func unescapedLater(_ text: borrowing Ref<RustStr>) async throws -> Swift.String
@inlinable nonisolated(nonsending) public func unescapedMaybe(_ text: Swift.String?) async throws -> Swift.String?
@inlinable public func unzeroed(_ bytes: borrowing Ref<RustSliceU8>) throws(CheckError) -> Bytes
@inlinable public func deprecated(_ note: Swift.UInt8) -> Swift.UInt8
@inlinable public func deprecated_(_ note: Swift.UInt8) -> Swift.UInt8
@inlinable public func all(_ note: Swift.UInt8) -> Swift.UInt8
@inlinable public func all_(_ note: Swift.UInt8) -> Swift.UInt8
@available(*, deprecated) @inlinable public func knob(_ dial: Dial) -> Knob
@available(*, deprecated, message: "read its `level`") @inlinable nonisolated(nonsending) public func levelLater(_ dial: Dial) async throws -> Swift.UInt64
@inlinable public func turned(_ dial: Dial, _ turner: any Turner) throws(Error) -> Dial
@inlinable public func undone(_ undo: any Undo, _ n: Swift.UInt32) -> Swift.UInt32
@inlinable public func unwound() -> Swift.UInt32
@inlinable public func measured(_ f: @Sendable () -> Swift.UInt) -> Swift.UInt
@inlinable public func negated(_ f: @Sendable () -> Swift.Int) -> Swift.Int
@inlinable public func lettered(_ f: @Sendable () -> Swift.Unicode.Scalar) -> Swift.Unicode.Scalar
@inlinable nonisolated(nonsending) public func letteredSoon(_ f: @escaping @Sendable () -> Swift.Unicode.Scalar) async throws -> Swift.Unicode.Scalar
@inlinable nonisolated(nonsending) public func letteredSoon(local: borrowing Local, _ f: @escaping @Sendable () -> Swift.Unicode.Scalar) async throws -> Swift.Unicode.Scalar
@inlinable nonisolated(nonsending) public func letteredLater(_ f: @escaping @Sendable () -> Swift.Unicode.Scalar) async throws -> Swift.Unicode.Scalar
@inlinable nonisolated(nonsending) public func letteredLater(local: borrowing Local, _ f: @escaping @Sendable () -> Swift.Unicode.Scalar) async throws -> Swift.Unicode.Scalar
@inlinable nonisolated(nonsending) public func letteredWithLocal(_ f: @escaping @Sendable (borrowing Local) -> Swift.Unicode.Scalar) async throws -> Swift.Unicode.Scalar
@inlinable public func bumped(_ n: inout RefMut<Swift.UInt32>, _ f: @Sendable () -> Swift.Unicode.Scalar) throws(CheckError) -> Swift.Unicode.Scalar
@inlinable public func stretched(_ stretch: any Stretch) -> Swift.UInt
@inlinable public func halve(_ v: Swift.UInt32) throws(UnitError) -> Swift.UInt32
@inlinable public func sharedPinboard() -> Pinboard
@inlinable public func isSharedPinboard(_ pinboard: borrowing Pinboard, _ text: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.Bool
@inlinable public func sharedGauge() -> Gauge
@inlinable public func isSharedGauge(_ gauge: borrowing Gauge, _ level: Swift.UInt64) throws(CheckError) -> Swift.Bool
@inlinable public func doubledResults(_ results: [RustResult<Swift.UInt32, Swift.String>]) -> [RustResult<Swift.UInt32, Swift.String>]
@inlinable public func results(_ n: Swift.UInt32) -> [RustResult<Swift.UInt32, Swift.String>]
@inlinable public func described(_ results: [RustResult<Swift.UInt32, Swift.String>]) -> Swift.String
@inlinable public func given(_ v: Option<Swift.UInt32>?) -> Swift.String
@inlinable public func spelled(_ n: Swift.UInt32) -> Option<Swift.String>?
@inlinable public func sumThree(_ v: FixedArray3<Swift.UInt16>) -> Swift.UInt32
@inlinable public func sumPairs(_ v: [FixedArray2<Swift.UInt32>]) -> Swift.UInt64
@inlinable public func sumTriples(_ v: [FixedArray3<Swift.UInt32>]) -> Swift.UInt64
@inlinable public func negatedWide(_ v: I128) -> I128
@inlinable public func wordCounts(_ text: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> [(Swift.String, Swift.UInt32)]
@inlinable public func countOf(_ counts: [(Swift.String, Swift.UInt32)], _ word: borrowing some View_api_str_arg & ~Copyable & ~Escapable) throws(CheckError) -> Swift.UInt32
@inlinable public func grid(_ n: Swift.UInt32) -> Grid
@inlinable public func sameGrid(_ a: Grid, _ b: Grid) -> Swift.Bool
@inlinable public func doubledCounts(_ counts: [Swift.UInt32: Swift.UInt32]) -> [Swift.UInt32: Swift.UInt32]
@inlinable public func fallen() -> Swift.String
@inlinable public func internedName(_ name: StaticStr) -> Swift.String
@inlinable public func firstWord(_ text: borrowing Ref<RustStr>) throws(CheckError) -> Ref<RustStr>
@inlinable public func head(_ bytes: borrowing Ref<RustSliceU8>, _ n: Swift.UInt32) throws(CheckError) -> Ref<RustSliceU8>
@inlinable public func catalog(_ first: borrowing some BookRef & ~Copyable, _ second: borrowing some BookRef & ~Copyable, _ fail: Swift.Bool) throws(CallError<BorrowError<Ref<Book>>>) -> (Ref<Book>, Ref<Book>?, Swift.UInt32)
@inlinable public func pairMut(_ shelf: inout some ShelfRefMut & ~Copyable) throws(CheckError) -> (RefMut<Book>, RefMut<Book>)
@inlinable nonisolated(nonsending) public func readLater(_ book: inout some BookRefMut & ~Copyable, _ other: borrowing some BookRef & ~Copyable, _ first: borrowing some LeafRef & ~Copyable, _ second: borrowing some LeafRef & ~Copyable) async throws -> Swift.UInt32
@inlinable public func thicker(_ a: borrowing some BookRef & ~Copyable, _ b: borrowing some BookRef & ~Copyable) throws(CheckError) -> Ref<Book>
@inlinable public func classic() throws(CheckError) -> Ref<Book>
@inlinable public func firstOver(_ shelf: borrowing some ShelfRef & ~Copyable, _ than: borrowing some BookRef & ~Copyable) throws(CheckError) -> Ref<Book>
@inlinable public func sharedKeys() -> UniqueArray<Key>
@inlinable public func sharedKeyMap() -> UniqueArray<Tuple2<Key, Swift.UInt32>>
@inlinable public func hasEntry(_ keys: borrowing Ref<RustValue_api_hash_set_PathEntry>, _ key: PathEntry) throws(CheckError) -> Swift.Bool
@inlinable public func readWord(_ word: borrowing Ref<Word>) throws(CheckError) -> Swift.UInt32
@inlinable public func wordView(_ word: borrowing Ref<Word>) throws(CheckError) -> Ref<Word>
@inlinable public func labelName(_ label: borrowing Ref<Label>) throws(CheckError) -> Ref<RustValue_api_string>
@inlinable public func textOf(_ name: borrowing Ref<RustValue_api_string>) throws(CheckError) -> Ref<RustStr>
@inlinable public func suffix(_ points: borrowing Ref<RustValue_api_slice_Point>) throws(CheckError) -> Ref<RustValue_api_slice_Point>
@inlinable public func pointsView(_ points: borrowing Ref<RustValue_api_vec_Point>) throws(CheckError) -> Ref<RustValue_api_slice_Point>
@inlinable public func cowWords(_ label: borrowing some View_api_Label_arg & ~Copyable & ~Escapable) throws(CheckError) -> [Swift.String]
@inlinable public func firstTicket(_ items: borrowing Ref<RustValue_api_slice_Ticket>, _ fallback: Ticket) throws(CheckError) -> Ticket
@inlinable public func renameLabel(_ label: inout RefMut<Label>, _ name: Swift.String) throws(CheckError)
@inlinable public func arrayView(_ input: borrowing Ref<ArrayU8x3>) throws(CheckError) -> Ref<RustSliceU8>
@inlinable public func vecView(_ input: borrowing Ref<RustValue_api_vec_u8>) throws(CheckError) -> Ref<RustSliceU8>
@inlinable public func bytesView(_ input: borrowing Ref<RustValue_api_bytes>) throws(CheckError) -> Ref<RustSliceU8>
@inlinable public func crowded(_ reading: Reading, _ a: Stamp, _ b: Stamp, _ n0: Swift.UInt64, _ n1: Swift.UInt64, _ n2: Swift.UInt64, _ n3: Swift.UInt64, _ n4: Swift.UInt64, _ n5: Swift.UInt64, _ n6: Swift.UInt64, _ n7: Swift.UInt64, _ n8: Swift.UInt64, _ n9: Swift.UInt64, _ n10: Swift.UInt64, _ n11: Swift.UInt64, _ n12: Swift.UInt64, _ n13: Swift.UInt64, _ n14: Swift.UInt64, _ n15: Swift.UInt64, _ n16: Swift.UInt64, _ n17: Swift.UInt64, _ n18: Swift.UInt64, _ n19: Swift.UInt64, _ n20: Swift.UInt64, _ n21: Swift.UInt64, _ n22: Swift.UInt64, _ n23: Swift.UInt64, _ n24: Swift.UInt64, _ n25: Swift.UInt64, _ n26: Swift.UInt64, _ n27: Swift.UInt64, _ n28: Swift.UInt64, _ n29: Swift.UInt64, _ n30: Swift.UInt64, _ n31: Swift.UInt64, _ n32: Swift.UInt64, _ n33: Swift.UInt64, _ n34: Swift.UInt64, _ n35: Swift.UInt64, _ n36: Swift.UInt64, _ n37: Swift.UInt64, _ n38: Swift.UInt64, _ n39: Swift.UInt64, _ n40: Swift.UInt64, _ n41: Swift.UInt64, _ n42: Swift.UInt64, _ n43: Swift.UInt64, _ n44: Swift.UInt64, _ n45: Swift.UInt64, _ n46: Swift.UInt64, _ n47: Swift.UInt64, _ n48: Swift.UInt64, _ n49: Swift.UInt64, _ n50: Swift.UInt64, _ n51: Swift.UInt64, _ n52: Swift.UInt64, _ n53: Swift.UInt64, _ n54: Swift.UInt64, _ n55: Swift.UInt64, _ n56: Swift.UInt64, _ n57: Swift.UInt64, _ n58: Swift.UInt64, _ n59: Swift.UInt64, _ n60: Swift.UInt64, _ n61: Swift.UInt64, _ n62: Swift.UInt64, _ n63: Swift.UInt64, _ n64: Swift.UInt64, _ n65: Swift.UInt64, _ n66: Swift.UInt64, _ n67: Swift.UInt64, _ n68: Swift.UInt64, _ n69: Swift.UInt64, _ n70: Swift.UInt64, _ n71: Swift.UInt64, _ n72: Swift.UInt64, _ n73: Swift.UInt64, _ n74: Swift.UInt64, _ n75: Swift.UInt64, _ n76: Swift.UInt64, _ n77: Swift.UInt64, _ n78: Swift.UInt64, _ n79: Swift.UInt64, _ n80: Swift.UInt64, _ n81: Swift.UInt64, _ n82: Swift.UInt64, _ n83: Swift.UInt64, _ n84: Swift.UInt64, _ n85: Swift.UInt64, _ n86: Swift.UInt64, _ n87: Swift.UInt64, _ n88: Swift.UInt64, _ n89: Swift.UInt64, _ n90: Swift.UInt64, _ n91: Swift.UInt64, _ n92: Swift.UInt64, _ n93: Swift.UInt64, _ n94: Swift.UInt64, _ n95: Swift.UInt64, _ n96: Swift.UInt64, _ n97: Swift.UInt64, _ n98: Swift.UInt64, _ n99: Swift.UInt64, _ n100: Swift.UInt64, _ n101: Swift.UInt64, _ n102: Swift.UInt64, _ n103: Swift.UInt64, _ n104: Swift.UInt64, _ n105: Swift.UInt64, _ n106: Swift.UInt64, _ n107: Swift.UInt64, _ n108: Swift.UInt64, _ n109: Swift.UInt64, _ n110: Swift.UInt64, _ n111: Swift.UInt64, _ n112: Swift.UInt64, _ n113: Swift.UInt64, _ n114: Swift.UInt64, _ n115: Swift.UInt64, _ n116: Swift.UInt64, _ n117: Swift.UInt64, _ n118: Swift.UInt64) -> Swift.UInt64
@inlinable public func crammed(_ a: Moment, _ b: Moment, _ n0: Swift.UInt64, _ n1: Swift.UInt64, _ n2: Swift.UInt64, _ n3: Swift.UInt64, _ n4: Swift.UInt64, _ n5: Swift.UInt64, _ n6: Swift.UInt64, _ n7: Swift.UInt64, _ n8: Swift.UInt64, _ n9: Swift.UInt64, _ n10: Swift.UInt64, _ n11: Swift.UInt64, _ n12: Swift.UInt64, _ n13: Swift.UInt64, _ n14: Swift.UInt64, _ n15: Swift.UInt64, _ n16: Swift.UInt64, _ n17: Swift.UInt64, _ n18: Swift.UInt64, _ n19: Swift.UInt64, _ n20: Swift.UInt64, _ n21: Swift.UInt64, _ n22: Swift.UInt64, _ n23: Swift.UInt64, _ n24: Swift.UInt64, _ n25: Swift.UInt64, _ n26: Swift.UInt64, _ n27: Swift.UInt64, _ n28: Swift.UInt64, _ n29: Swift.UInt64, _ n30: Swift.UInt64, _ n31: Swift.UInt64, _ n32: Swift.UInt64, _ n33: Swift.UInt64, _ n34: Swift.UInt64, _ n35: Swift.UInt64, _ n36: Swift.UInt64, _ n37: Swift.UInt64, _ n38: Swift.UInt64, _ n39: Swift.UInt64, _ n40: Swift.UInt64, _ n41: Swift.UInt64, _ n42: Swift.UInt64, _ n43: Swift.UInt64, _ n44: Swift.UInt64, _ n45: Swift.UInt64, _ n46: Swift.UInt64, _ n47: Swift.UInt64, _ n48: Swift.UInt64, _ n49: Swift.UInt64, _ n50: Swift.UInt64, _ n51: Swift.UInt64, _ n52: Swift.UInt64, _ n53: Swift.UInt64, _ n54: Swift.UInt64, _ n55: Swift.UInt64, _ n56: Swift.UInt64, _ n57: Swift.UInt64, _ n58: Swift.UInt64, _ n59: Swift.UInt64, _ n60: Swift.UInt64, _ n61: Swift.UInt64, _ n62: Swift.UInt64, _ n63: Swift.UInt64, _ n64: Swift.UInt64, _ n65: Swift.UInt64, _ n66: Swift.UInt64, _ n67: Swift.UInt64, _ n68: Swift.UInt64, _ n69: Swift.UInt64, _ n70: Swift.UInt64, _ n71: Swift.UInt64, _ n72: Swift.UInt64, _ n73: Swift.UInt64, _ n74: Swift.UInt64, _ n75: Swift.UInt64, _ n76: Swift.UInt64, _ n77: Swift.UInt64, _ n78: Swift.UInt64, _ n79: Swift.UInt64, _ n80: Swift.UInt64, _ n81: Swift.UInt64, _ n82: Swift.UInt64, _ n83: Swift.UInt64, _ n84: Swift.UInt64, _ n85: Swift.UInt64, _ n86: Swift.UInt64, _ n87: Swift.UInt64, _ n88: Swift.UInt64, _ n89: Swift.UInt64, _ n90: Swift.UInt64, _ n91: Swift.UInt64, _ n92: Swift.UInt64, _ n93: Swift.UInt64, _ n94: Swift.UInt64, _ n95: Swift.UInt64, _ n96: Swift.UInt64, _ n97: Swift.UInt64, _ n98: Swift.UInt64, _ n99: Swift.UInt64, _ n100: Swift.UInt64, _ n101: Swift.UInt64, _ n102: Swift.UInt64, _ n103: Swift.UInt64, _ n104: Swift.UInt64, _ n105: Swift.UInt64, _ n106: Swift.UInt64, _ n107: Swift.UInt64, _ n108: Swift.UInt64, _ n109: Swift.UInt64, _ n110: Swift.UInt64, _ n111: Swift.UInt64, _ n112: Swift.UInt64, _ n113: Swift.UInt64, _ n114: Swift.UInt64, _ n115: Swift.UInt64, _ n116: Swift.UInt64, _ n117: Swift.UInt64, _ n118: Swift.UInt64, _ n119: Swift.UInt64, _ n120: Swift.UInt64, _ n121: Swift.UInt64, _ n122: Swift.UInt64, _ n123: Swift.UInt64) -> Swift.UInt64
@inlinable public func pathKeys(_ keys: [PathBuf]) -> [PathBuf]
@inlinable public func pathEntries(_ keys: [PathEntry]) -> [PathEntry]
@inlinable public func pathSets(_ keys: [[PathBuf]]) -> [[PathBuf]]
@inlinable public func pathMaps(_ keys: [[(PathBuf, Swift.UInt32)]]) -> [[(PathBuf, Swift.UInt32)]]
@inlinable public func pathTree(_ keys: [(PathBuf, Swift.UInt32)]) -> [(PathBuf, Swift.UInt32)]
@inlinable public func pathMembers(_ keys: [PathBuf]) -> [PathBuf]
@inlinable public func keyFields(_ keys: [KeyFields]) -> [KeyFields]
@inlinable public func taggedMap(_ keys: [(Tagged, Swift.UInt32)]) -> [(Tagged, Swift.UInt32)]
@inlinable public func taggedTree(_ keys: [Tagged]) -> [Tagged]
@inlinable public func taggedKeys(_ keys: [[Tagged]]) -> [[Tagged]]
@inlinable public func taggedOuters(_ keys: [TaggedOuter]) -> [TaggedOuter]
@inlinable public func tagChoices(_ keys: [TagChoice]) -> [TagChoice]
@inlinable public func tagAliases(_ keys: [TagAlias]) -> [TagAlias]
@inlinable public func tagPairs(_ keys: [(Tagged?, FixedArray2<Tagged>)]) -> [(Tagged?, FixedArray2<Tagged>)]
@inlinable public func keyArrays(_ keys: [FixedArray2<Swift.UInt32>]) -> [FixedArray2<Swift.UInt32>]
@inlinable public func keyPoints(_ keys: [[FixedArray2<Swift.UInt32>?]]) -> [[FixedArray2<Swift.UInt32>?]]
@inlinable public func keyLimits(_ keys: [BoundsU64]) -> [BoundsU64]
@inlinable public func keyNested(_ keys: [[[(FixedArray2<Swift.UInt32>, PathBuf)]]]) -> [[[(FixedArray2<Swift.UInt32>, PathBuf)]]]
@inlinable public func keyTrees(_ keys: [[[Swift.UInt32]]]) -> [[[Swift.UInt32]]]
@inlinable public func keyVectors(_ keys: [[[Swift.UInt32]]]) -> [[[Swift.UInt32]]]
@inlinable public func keySequences(_ keys: [([Swift.String], [Swift.String])]) -> [([Swift.String], [Swift.String])]
@inlinable public func keyBlocks(_ keys: [[Swift.UInt32]]) -> [[Swift.UInt32]]
@inlinable public func cellMap(_ keys: [(Cell, Swift.UInt32)]) -> [(Cell, Swift.UInt32)]
@inlinable public func keyBytes(_ keys: [Bytes]) -> [Bytes]
@inlinable public func keyFixed(_ keys: [ArrayU8x4]) -> [ArrayU8x4]
@inlinable public func keySockets(_ keys: [SocketAddr]) -> [SocketAddr]
@inlinable public func keySocketsV4(_ keys: [SocketAddrV4]) -> [SocketAddrV4]
@inlinable public func keySocketsV6(_ keys: [SocketAddrV6]) -> [SocketAddrV6]
@inlinable public func keyIps(_ keys: [IpAddr]) -> [IpAddr]
@inlinable public func keyRanges(_ keys: [RangeU32]) -> [RangeU32]
@inlinable public func keyBounds(_ keys: [BoundU64]) -> [BoundU64]
@inlinable public func keyNumbers(_ keys: [(RustDuration, NonZero<Swift.UInt32>, U128, I128)]) -> [(RustDuration, NonZero<Swift.UInt32>, U128, I128)]
@inlinable public func keyTuple(_ keys: [([Swift.UInt32], Option<Swift.UInt32>?, RustResult<Swift.UInt32, Swift.String>, SocketAddr)]) -> [([Swift.UInt32], Option<Swift.UInt32>?, RustResult<Swift.UInt32, Swift.String>, SocketAddr)]
@inlinable public func keyHandles(_ keys: consuming UniqueArray<Key>) throws(CheckError) -> UniqueArray<Key>
@inlinable public func keyHandleMap(_ keys: consuming UniqueArray<Tuple2<Key, Swift.UInt32>>) throws(CheckError) -> UniqueArray<Tuple2<Key, Swift.UInt32>>
@inlinable public func keyHandleLists(_ keys: consuming UniqueArray<UniqueArray<Key>>) throws(CheckError) -> UniqueArray<UniqueArray<Key>>
@inlinable public func keyHandlePairs(_ keys: consuming UniqueArray<Tuple2<Key, [Swift.UInt32]>>) throws(CheckError) -> UniqueArray<Tuple2<Key, [Swift.UInt32]>>
@inlinable public func keyBags(_ keys: consuming UniqueArray<KeyBag>) throws(CheckError) -> UniqueArray<KeyBag>
@inlinable public func copyKeys(_ keys: [KeyRef_]) throws(CheckError) -> [KeyRef_]
@inlinable public func idKeys(_ keys: [IdKey]) throws(CheckError) -> [IdKey]
@inlinable public func uniqueKeys(_ keys: consuming UniqueArray<UniqueKey>) throws(CheckError) -> UniqueArray<UniqueKey>
@inlinable public func uniqueMap(_ keys: consuming UniqueArray<Tuple2<UniqueKey, Swift.UInt32>>) throws(CheckError) -> UniqueArray<Tuple2<UniqueKey, Swift.UInt32>>
@inlinable public func uniqueLists(_ keys: consuming UniqueArray<UniqueArray<UniqueKey>>) throws(CheckError) -> UniqueArray<UniqueArray<UniqueKey>>
@inlinable public func uniqueTrees(_ keys: consuming UniqueArray<UniqueArray<UniqueKey>>) throws(CheckError) -> UniqueArray<UniqueArray<UniqueKey>>
@inlinable public func jniOne() -> Swift.UInt32
@inlinable public func polarPoint(_ distance: Swift.UInt32) -> PolarPoint?
@inlinable public func macrosStreamed(_ streams: MacrosStreams, _ errno: Swift.UInt8) -> Swift.UInt32
@inlinable public func clashAny(_ typeUrl: Swift.String) -> ClashAny
@inlinable public func clashCandidate(_ at: Swift.UInt8) -> ClashCandidate
@inlinable public func clashIgnore(_ arg0: Swift.UInt8, _ arg1: Swift.UInt8, _ arg2: Swift.UInt8) -> Swift.UInt8
@inlinable public func clashEmpty() -> ClashEmptyString
@inlinable public func clashDescribed(_ described: ClashDescribed) -> Swift.UInt32
@inlinable public func clashWaited(_ source: any ClashSource) -> Swift.UInt8
@inlinable public func clashUnderscored(_ underscored: ClashUnderscored, _ op: ClashOp, _ change: ClashChange) -> Swift.UInt32
@inlinable public func clashUnderscoredNext(_ underscored: ClashUnderscored, _ change: ClashChange) -> (ClashUnderscored, ClashChange)
@inlinable public func clashErased(_ eraser: any ClashEraser) -> Swift.UInt32
@inlinable public func clashNotches(_ n: Swift.UInt32) -> UniqueArray<ClashNotch>
@inlinable public func clashShifted(_ at: Swift.UInt8, _ shift: ClashShift) -> Swift.UInt8
@inlinable public func clashCounted(_ count: any ClashCount) -> Swift.UInt32
@inlinable public func clashErase_() -> Swift.UInt8
@inlinable public func clashErase() -> Swift.UInt8
@inlinable public func clashLend_() throws(CheckError) -> Swift.UInt32
@inlinable public func clashLend_(store: borrowing ClashStore) throws(CheckError) -> Swift.UInt32
@inlinable public func clashLend() -> Swift.UInt32
@inlinable public func clashRun(_ work2: @Sendable () -> Swift.UInt8, _ work: Swift.UInt8) -> Swift.UInt32
@inlinable public func clashAudible(_ tone: ClashTone) throws(VecClashToneError) -> ClashTone
@inlinable public func clashNested(_ a: ((Swift.UInt8, Swift.UInt16), Swift.UInt32)?, _ b: (Swift.UInt8, Swift.UInt16, Swift.UInt32)?) -> Swift.UInt32
@inlinable public func clashAudioEncoderFinish() -> Swift.UInt8
@inlinable public func clashAudioEncoderFinish_() -> Swift.UInt8
@inlinable public func emitFromThread(_ log: any Log, _ lines: Bytes) throws(CheckError) -> Swift.UInt32
@inlinable nonisolated(nonsending) public func emitLater(_ log: any Log, _ lines: Bytes) async throws -> Swift.UInt32
@inlinable public func logReleased(_ log: any Log, _ line: Swift.String) throws(CheckError)
@inlinable public func releaseLogs() throws(CheckError)
@inlinable nonisolated(nonsending) public func logOnDrop(_ log: any Log) async throws
@inlinable nonisolated(nonsending) public func pendHolding(_ token: consuming Token) async throws
@inlinable public func logWaker(_ log: any Log) throws(CheckError) -> @Sendable () -> Void
@inlinable public func hook(_ f: @escaping @Sendable () -> Void) throws(CheckError)
@inlinable public func unhook() throws(CheckError)

// Rust2Std/std.swift
public struct Ipv4Addr: Hashable, Sendable {
	public var bits: UInt32
	@inlinable public init(bits: UInt32)
	@inlinable public init(_ a: UInt8, _ b: UInt8, _ c: UInt8, _ d: UInt8)
	@inlinable public init?(octets: some Swift.Collection<UInt8>)
	@inlinable public var octets: [UInt8] { get }
}
public struct Ipv6Addr: Hashable, Sendable {
	public var bits: U128
	@inlinable public init(bits: U128)
	@inlinable public init?(octets: some Swift.Collection<UInt8>)
	@inlinable public var octets: [UInt8] { get }
}
public enum IpAddr: Hashable, Sendable {
	case v4(Ipv4Addr)
	case v6(Ipv6Addr)
}
public struct SocketAddrV4: Hashable, Sendable {
	public var ip: Ipv4Addr
	public var port: UInt16
	@inlinable public init(ip: Ipv4Addr, port: UInt16)
}
public struct SocketAddrV6: Hashable, Sendable {
	public var ip: Ipv6Addr
	public var port: UInt16
	public var flowinfo: UInt32
	public var scopeId: UInt32
	@inlinable public init(ip: Ipv6Addr, port: UInt16, flowinfo: UInt32 = 0, scopeId: UInt32 = 0)
}
public enum SocketAddr: Hashable, Sendable {
	case v4(SocketAddrV4)
	case v6(SocketAddrV6)
	@inlinable public init(ip: IpAddr, port: UInt16)
	@inlinable public var ip: IpAddr { get }
	@inlinable public var port: UInt16 { get }
}
public struct RustDuration: Hashable, Comparable, Sendable {
	public let secs: UInt64
	public let nanos: UInt32
	@unsafe @inlinable public init(unsafeC c: std_duration)
	@inlinable public init(secs: UInt64, nanos: UInt32) throws(CheckError)
	@inlinable public static func seconds(_ secs: UInt64) -> RustDuration
	@inlinable public static func milliseconds(_ millis: UInt64) -> RustDuration
	@inlinable public static func microseconds(_ micros: UInt64) -> RustDuration
	@inlinable public static func nanoseconds(_ nanos: UInt64) -> RustDuration
	@inlinable public init(_ duration: Swift.Duration) throws(CheckError)
	@inlinable public var duration: Swift.Duration { get }
	@inlinable public static func < (a: RustDuration, b: RustDuration) -> Bool
}
public struct PathBuf: Hashable, Sendable, Swift.ExpressibleByStringLiteral {
	public let bytes: Bytes
	@inlinable public init(bytes: Bytes)
	@inlinable public init(_ string: Swift.String)
	@inlinable public init(stringLiteral string: Swift.String)
	@inlinable public var string: Swift.String? { get }
}
public struct Bytes: Hashable, Sendable, RandomAccessCollection {
	@inlinable public init(owner: _BufOwner)
	@unsafe @inlinable public var unsafeStorage: Data { get }
	@unsafe @inlinable public var unsafeOwner: _BufOwner? { get }
	@inlinable public init()
	@inlinable public init(_ data: Data)
	@inlinable public init(_ bytes: some Swift.Sequence<Swift.UInt8>)
	@inlinable public init(_ span: borrowing Swift.Span<Swift.UInt8>)
	@inlinable public var data: Data { get }
	@inlinable public var startIndex: Swift.Int { get }
	@inlinable public var endIndex: Swift.Int { get }
	@inlinable public subscript(i: Swift.Int) -> Swift.UInt8 { get }
	@inlinable public subscript(bounds: Swift.Range<Swift.Int>) -> Bytes { get }
	@inlinable public func withSpan<R: ~Copyable>(_ body: (Swift.Span<Swift.UInt8>) throws -> R) rethrows -> R
	@inlinable public static func == (a: Bytes, b: Bytes) -> Swift.Bool
	@inlinable public func hash(into hasher: inout Swift.Hasher)
}
public struct U128: Hashable, Comparable, Sendable, CustomStringConvertible, Swift.ExpressibleByIntegerLiteral {
	public var high: UInt64
	public var low: UInt64
	@inlinable public init(high: UInt64, low: UInt64)
	@inlinable public init(_ value: UInt64)
	@inlinable public init(integerLiteral value: UInt64)
	@inlinable public static func < (a: U128, b: U128) -> Bool
	@inlinable public var description: Swift.String { get }
}
public struct I128: Hashable, Comparable, Sendable, CustomStringConvertible, Swift.ExpressibleByIntegerLiteral {
	public var high: Int64
	public var low: UInt64
	@inlinable public init(high: Int64, low: UInt64)
	@inlinable public init(_ value: Int64)
	@inlinable public init(integerLiteral value: Int64)
	@inlinable public static func < (a: I128, b: I128) -> Bool
	@inlinable public var description: Swift.String { get }
}
public struct NonZero<T: Hashable & Comparable & Sendable & CustomStringConvertible & Swift.ExpressibleByIntegerLiteral>: Hashable, Comparable, Sendable, CustomStringConvertible {
	public let value: T
	@unsafe @inlinable public init(unsafeUnchecked value: T)
	@inlinable public init(_ value: T) throws(CheckError)
	@inlinable public static func < (a: NonZero, b: NonZero) -> Swift.Bool
	@inlinable public var description: Swift.String { get }
}
public enum Option<Wrapped: ~Copyable>: ~Copyable {
	case none
	case some(Wrapped)
}
extension Option: Copyable where Wrapped: Copyable {}
extension Option: Sendable where Wrapped: Sendable & ~Copyable {}
extension Option: Equatable where Wrapped: Equatable {}
extension Option: Hashable where Wrapped: Hashable {}
extension Option where Wrapped: ~Copyable {
	@inlinable public init(_ optional: consuming Wrapped?)
}
extension Option {
	@inlinable public var optional: Wrapped? { get }
}
public enum RustResult<Success: ~Copyable, Failure: ~Copyable>: ~Copyable {
	case ok(Success)
	case err(Failure)
}
extension RustResult: Copyable where Success: Copyable, Failure: Copyable {}
extension RustResult: Sendable where Success: Sendable & ~Copyable, Failure: Sendable & ~Copyable {}
extension RustResult: Equatable where Success: Equatable, Failure: Equatable {}
extension RustResult: Hashable where Success: Hashable, Failure: Hashable {}
public struct UnitError: Swift.Error, Hashable, Sendable, CustomStringConvertible {
	@inlinable public init()
	@inlinable public var description: Swift.String { get }
}
public struct CheckError: Swift.Error, CustomStringConvertible, Sendable {
	public let function: Swift.String
	public let message: Swift.String
	@inlinable public init(function: Swift.String, message: Swift.String)
	@inlinable public var description: Swift.String { get }
}
public enum CallError<E: Swift.Error>: Swift.Error, CustomStringConvertible {
	case check(CheckError)
	case err(E)
	@inlinable public var description: Swift.String { get }
}
public enum SeekOrigin: Sendable {
	case start
	case current
	case end
}
public protocol SeekableReader {
	mutating func read(into buffer: UnsafeMutableRawBufferPointer) throws -> Swift.Int
	mutating func seek(offset: Swift.Int64, from origin: SeekOrigin) throws -> Swift.UInt64
	mutating func seek(start offset: Swift.UInt64) throws -> Swift.UInt64
}
extension SeekableReader {
	@inlinable public mutating func seek(start offset: Swift.UInt64) throws -> Swift.UInt64
}
public final class _BufOwner: @unchecked Swift.Sendable {
	@unsafe @inlinable public init(unsafeBuf buf: std_buf)
	@unsafe @inlinable public func unsafeShare(_ raw: UnsafeRawBufferPointer) -> std_buf
}
public struct StaticStr: Swift.Sendable {
	public let value: Swift.String
	@inlinable public init(_ text: Swift.String)
}
public struct StaticBytes: Swift.Sendable {
	public let value: Bytes
	@inlinable public init(_ bytes: some Swift.Sequence<Swift.UInt8>)
}
