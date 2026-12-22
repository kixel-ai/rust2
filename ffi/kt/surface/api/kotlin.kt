// api.kt
fun Str.asRef(): BorrowedStr
fun Bytes.asRef(): BorrowedBytes
class ArrayTaggedx2(items: kotlin.collections.List<rust2.std.Key<api.Tagged>>) : rust2.std.HandleBearing {
	@rust2.std.RuntimeApi override val __hasHandle = values.any { rust2.std.Eq.member(it) }
	val size: kotlin.Int
	operator fun get(index: kotlin.Int): rust2.std.Key<api.Tagged>
	fun toList(): kotlin.collections.List<rust2.std.Key<api.Tagged>>
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
class ArrayU32x2(items: kotlin.collections.List<kotlin.UInt>) : rust2.std.HandleBearing {
	@rust2.std.RuntimeApi override val __hasHandle = values.any { rust2.std.Eq.member(it) }
	val size: kotlin.Int
	@kotlin.jvm.JvmName("get") operator fun get(index: kotlin.Int): kotlin.UInt
	fun toList(): kotlin.collections.List<kotlin.UInt>
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
enum class Bound {
	UNBOUNDED,
	INCLUDED,
	EXCLUDED,
}
data class BoundIsize(val kind: Bound, @get:kotlin.jvm.JvmName("getValue-kotlin") val value: rust2.std.ISize) {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {}
}
data class BoundU64(val kind: Bound, @get:kotlin.jvm.JvmName("getValue") val value: kotlin.ULong) {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {}
}
data class BoundsU64(val start: BoundU64, val end: BoundU64)
data class RangeU32(@get:kotlin.jvm.JvmName("getStart") val start: kotlin.UInt, @get:kotlin.jvm.JvmName("getEnd") val end: kotlin.UInt) {
	companion object {}
}
data class RangeU64(@get:kotlin.jvm.JvmName("getStart") val start: kotlin.ULong, @get:kotlin.jvm.JvmName("getEnd") val end: kotlin.ULong) {
	companion object {}
}
data class RangeUsize(@get:kotlin.jvm.JvmName("getStart-kotlin") val start: rust2.std.USize, @get:kotlin.jvm.JvmName("getEnd-kotlin") val end: rust2.std.USize) {
	companion object {}
}
class ArrayU8x3(bytes: ByteArray) {
	operator fun get(index: Int): Byte
	fun toByteArray(): ByteArray
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
}
class ArrayU8x4(bytes: ByteArray) {
	operator fun get(index: Int): Byte
	fun toByteArray(): ByteArray
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
}
data class Parcel(val mark: api.Mark, val payload: rust2.std.Bytes)
data class NeedleF32(val level: kotlin.Float) {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
data class Weighted(@get:kotlin.jvm.JvmName("getScore-kotlin") val score: api.Score, @get:kotlin.jvm.JvmName("getWeight") val weight: kotlin.UInt) {
	@kotlin.jvm.JvmName("total") fun total(): kotlin.ULong
	companion object {}
}
data class Stamped(@get:kotlin.jvm.JvmName("getAt-kotlin") val at: api.Stamp, @get:kotlin.jvm.JvmName("getCount") val count: kotlin.UInt) {
	@kotlin.jvm.JvmName("total") fun total(): kotlin.ULong
	companion object {}
}
data class CancellationError(@get:kotlin.jvm.JvmName("getCode") val code: kotlin.UInt) {
	companion object {}
}
data class PacketBatch(val packet: api.Packet, val parts: kotlin.collections.List<rust2.std.Str>, @get:kotlin.jvm.JvmName("getTail") val tail: kotlin.UShortArray) {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {}
}
data class Hasher(@get:kotlin.jvm.JvmName("getSeed") val seed: kotlin.UByte) {
	companion object {}
}
data class IdKey(@get:kotlin.jvm.JvmName("getId") val id: kotlin.UInt, val ignored: kotlin.Double, val kotlin: rust2.std.PathBuf, val handle: api.CopyKey?) : rust2.std.Keyable {
	@rust2.std.RuntimeApi override fun __keyClone(): kotlin.Any
	@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {}
}
data class Size(@get:kotlin.jvm.JvmName("getWidth") val width: kotlin.UInt, @get:kotlin.jvm.JvmName("getHeight") val height: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {}
}
data class Point(val x: kotlin.Int, val y: kotlin.Int) {
	fun debug(): kotlin.String
	fun offset(dx: kotlin.Int, dy: kotlin.Int): api.Point
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Point
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("getX_") fun getX(): kotlin.Int
	}
}
data class Label(val name: rust2.std.Str, val at: api.Point?, val ttl: rust2.std.Duration?) : rust2.std.Arg<api.Label> {
	fun debug(): kotlin.String
}
data class Note(val text: rust2.std.Str?) {
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Note
	}
}
data class Reading(val ok: kotlin.Boolean, val level: kotlin.Float, val ratio: kotlin.Double, @get:kotlin.jvm.JvmName("getMark-kotlin") val mark: rust2.std.Scalar, val shape: api.Shape, val at: api.Point, val note: rust2.std.Str, @get:kotlin.jvm.JvmName("getCount") val count: kotlin.ULong, val offset: kotlin.Byte, @get:kotlin.jvm.JvmName("getLen-kotlin") val len: rust2.std.USize, @get:kotlin.jvm.JvmName("getTag") val tag: kotlin.UShort) {
	fun debug(): kotlin.String
	fun next(): api.Reading?
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {}
}
data class Packaged(@get:kotlin.jvm.JvmName("getApi") val api: kotlin.UInt) {
	fun debug(): kotlin.String
	fun point(): api.Point
	fun shape(): api.Shape
	companion object {}
}
data class Atlas(val points: kotlin.collections.List<kotlin.Pair<rust2.std.Str, api.Point>>, val ids: kotlin.collections.List<kotlin.UInt>) {
	fun debug(): kotlin.String
	fun with(name: rust2.std.Arg<rust2.std.Str>, at: api.Point): api.Atlas
}
data class Span(val bounds: kotlin.Pair<kotlin.UInt, kotlin.UInt>, val named: kotlin.Pair<rust2.std.Str, api.Shape>?) : rust2.std.Arg<api.Span> {
	fun debug(): kotlin.String
}
data class Window(val range: api.RangeU64, val end: api.BoundU64) {
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("contains") fun contains(n: kotlin.ULong): kotlin.Boolean
}
@kotlin.jvm.JvmInline value class Ticket internal constructor(internal val bits: Long) {
	fun debug(): kotlin.String
	fun number(): kotlin.UInt
	fun wait()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") fun new(number: kotlin.UInt): api.Ticket
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("clones") fun clones(): kotlin.UInt
	}
}
data class Seat(val mark: api.Mark, @get:kotlin.jvm.JvmName("getRow") val row: kotlin.UInt) {
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("count") fun count(): kotlin.ULong
	companion object {}
}
@kotlin.jvm.JvmInline value class Stamp internal constructor(internal val bits: Long) : kotlin.Comparable<Stamp> {
	fun debug(): kotlin.String
	fun partialCompareTo(other: api.Stamp): kotlin.Int?
	override fun compareTo(other: api.Stamp): kotlin.Int
	fun secs(): kotlin.ULong
	fun whole(): api.Stamp
	fun later(other: api.Stamp): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default-kotlin") fun default(): api.Stamp
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromMillis-kotlin") fun fromMillis(millis: kotlin.ULong): api.Stamp
	}
}
class Moment internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("millis") fun millis(): kotlin.ULong
	@kotlin.jvm.JvmName("after") fun after(ticks: kotlin.ULong): api.Moment
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(ticks: kotlin.ULong, rate: kotlin.ULong): api.Moment?
	}
}
class LongArray_ internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("c") fun c(): kotlin.ULong
	fun also(f: (kotlin.ULong) -> kotlin.Unit)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(low: kotlin.ULong, high: kotlin.ULong): api.LongArray_
	}
}
data class JvmField(@get:kotlin.jvm.JvmName("getN") val n: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {}
}
data class JvmStatic(@get:kotlin.jvm.JvmName("getN") val n: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {}
}
data class OptIn(@get:kotlin.jvm.JvmName("getN") val n: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {}
}
class Wide internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("sum") fun sum(): kotlin.ULong
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(seed: kotlin.ULong): api.Wide
	}
}
data class Clocked(val at: api.Moment, @get:kotlin.jvm.JvmName("getCount") val count: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {}
}
class Rated internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("scale") fun scale(): kotlin.ULong
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(count: kotlin.ULong, scale: kotlin.ULong): api.Rated
	}
}
@kotlin.jvm.JvmInline value class Score internal constructor(internal val bits: Long) {
	fun debug(): kotlin.String
	fun count(): kotlin.ULong
	fun add(other: api.Score): api.Score
	fun doubled(): api.Score
	fun take(): kotlin.Pair<api.Score, kotlin.ULong>
	fun note(mark: api.Mark): kotlin.Pair<api.Score, kotlin.ULong>
	fun absorb(other: RefMut<api.Score>): kotlin.Triple<api.Score, kotlin.ULong, kotlin.ULong>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("of-kotlin") fun of(count: kotlin.ULong): api.Score
	}
}
class Hits internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getHitsGet") val hitsGet: kotlin.ULong
	@kotlin.jvm.JvmName("hitsSet") fun hitsSet(value: kotlin.ULong): api.Hits
	@get:kotlin.jvm.JvmName("getMissesGet") val missesGet: kotlin.ULong
	@kotlin.jvm.JvmName("missesSet") fun missesSet(value: kotlin.ULong): api.Hits
	fun add(other: api.Hits): api.Hits
	fun eq(other: api.Hits): kotlin.Pair<api.Hits, kotlin.Boolean>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Hits
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("of") fun of(hits: kotlin.ULong, misses: kotlin.ULong): api.Hits
	}
}
class Regs internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getFcwGet") val fcwGet: kotlin.UShort
	@kotlin.jvm.JvmName("fcwSet") fun fcwSet(value: kotlin.UShort): api.Regs
	@get:kotlin.jvm.JvmName("getWideGet") val wideGet: kotlin.ULong
	@kotlin.jvm.JvmName("wideSet") fun wideSet(value: kotlin.ULong): api.Regs
	val atGet: api.Point
	fun atSet(value: api.Point): api.Regs
	@get:kotlin.jvm.JvmName("getTagGet") val tagGet: kotlin.UByte
	@kotlin.jvm.JvmName("tagSet") fun tagSet(value: kotlin.UByte): api.Regs
	@kotlin.jvm.JvmName("seed") fun seed(): kotlin.UByte
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(fcw: kotlin.UShort, wide: kotlin.ULong, at: api.Point): api.Regs
	}
}
class Extent internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getStartGet") val startGet: kotlin.ULong
	@kotlin.jvm.JvmName("startSet") fun startSet(value: kotlin.ULong): api.Extent
	@kotlin.jvm.JvmName("end") fun end(): kotlin.ULong
	@kotlin.jvm.JvmName("slide") fun slide(by: kotlin.ULong): kotlin.Pair<api.Extent, kotlin.ULong>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(start: kotlin.ULong, len: kotlin.ULong): api.Extent
	}
}
data class Badged(val badge: api.Badge) {
	fun onOwnThread(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Badged
	}
}
data class MaybeBadged(val badge: api.Badge?) {
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.MaybeBadged
	}
}
class Loose internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("tag") fun tag(): kotlin.UInt
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(n: kotlin.UInt, tag: kotlin.UInt): api.Loose
	}
}
data class PlainFields(@get:kotlin.jvm.JvmName("getN") val n: kotlin.ULong, val on: kotlin.Boolean) {
	fun debug(): kotlin.String
	companion object {}
}
data class Packet(@get:kotlin.jvm.JvmName("getSeq") val seq: kotlin.UInt, val payload: rust2.std.Bytes) {
	fun advance(): api.Packet
	companion object {}
}
data class ByteFields(val payload: rust2.std.Bytes, val extra: rust2.std.Bytes?, val parts: kotlin.collections.List<rust2.std.Bytes>, val item: api.ByteItem) : rust2.std.Arg<api.ByteFields>
data class PairSizeU8(val left: api.Size, @get:kotlin.jvm.JvmName("getRight") val right: kotlin.UByte) {
	fun debug(): kotlin.String
	fun swap(): api.PairU8Size
	companion object {}
}
data class PairNonZeroU16(@get:kotlin.jvm.JvmName("getLeft-kotlin") val left: rust2.std.NonZeroU16, @get:kotlin.jvm.JvmName("getRight-kotlin") val right: rust2.std.NonZeroU16) {
	fun debug(): kotlin.String
	fun swap(): api.PairNonZeroU16
	fun even(): kotlin.Boolean
	companion object {}
}
data class PairU32(@get:kotlin.jvm.JvmName("getLeft") val left: kotlin.UInt, @get:kotlin.jvm.JvmName("getRight") val right: kotlin.UInt) {
	fun debug(): kotlin.String
	fun swap(): api.PairU32
	fun even(): kotlin.Boolean
	@kotlin.jvm.JvmName("sum") fun sum(): kotlin.UInt
	fun besideSize(right: api.Size): api.PairU8Size
	companion object {}
}
data class PairU8Size(@get:kotlin.jvm.JvmName("getLeft") val left: kotlin.UByte, val right: api.Size) {
	fun debug(): kotlin.String
	fun swap(): api.PairSizeU8
	companion object {}
}
data class LeftRightU8(val value: api.RightU8) {
	fun debug(): kotlin.String
}
data class LeftU8(@get:kotlin.jvm.JvmName("getValue") val value: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {}
}
data class RightLeftU8(val value: api.LeftU8) {
	fun debug(): kotlin.String
}
data class RightU8(@get:kotlin.jvm.JvmName("getValue") val value: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {}
}
data class InnerU8(@get:kotlin.jvm.JvmName("getValue") val value: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {}
}
data class BoxedU16(@get:kotlin.jvm.JvmName("getValue") val value: kotlin.UShort) {
	fun debug(): kotlin.String
	companion object {}
}
data class BoxedU8(@get:kotlin.jvm.JvmName("getValue") val value: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {}
}
data class LogCount(@get:kotlin.jvm.JvmName("getKept") val kept: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {}
}
data class WrapU32(@get:kotlin.jvm.JvmName("getValue") val value: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {}
}
data class PolarTurn(@get:kotlin.jvm.JvmName("getWhole") val whole: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {}
}
data class Peer(val addr: rust2.std.SocketAddr, val names: kotlin.collections.List<rust2.std.Str>) {
	fun debug(): kotlin.String
	fun aliases(): kotlin.collections.List<rust2.std.Str>
	fun next(name: rust2.std.Arg<rust2.std.Str>): api.Peer
}
data class Shadowed(val other: kotlin.IntArray, @get:kotlin.jvm.JvmName("getA") val a: kotlin.UByte, @get:kotlin.jvm.JvmName("getB") val b: kotlin.UByte) {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {}
}
data class Numbers(@get:kotlin.jvm.JvmName("getU16s") val u16s: kotlin.UShortArray, @get:kotlin.jvm.JvmName("getU32s") val u32s: kotlin.UIntArray, @get:kotlin.jvm.JvmName("getU64s") val u64s: kotlin.ULongArray, val i8s: kotlin.ByteArray, val i16s: kotlin.ShortArray, val i32s: kotlin.IntArray, val i64s: kotlin.LongArray, val f32s: kotlin.FloatArray, val f64s: kotlin.DoubleArray, val some: kotlin.IntArray?) {
	fun debug(): kotlin.String
	fun reversed(): api.Numbers
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic fun edges(): api.Numbers
		@kotlin.jvm.JvmStatic fun zero(negative: kotlin.Boolean): api.Numbers
	}
}
data class Measure(val value: kotlin.Double, val numbers: api.Numbers) {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: kotlin.Double, negative: kotlin.Boolean): api.Measure
	}
}
data class LimitsBytes(val low: rust2.std.Bytes, val high: rust2.std.Bytes) {
	fun debug(): kotlin.String
}
data class LimitsDuration(val low: rust2.std.Duration, val high: rust2.std.Duration) {
	fun debug(): kotlin.String
}
data class Page(@get:kotlin.jvm.JvmName("getSize") val size: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Page
	}
}
data class Booth(val mark: api.Mark) {
	fun debug(): kotlin.String
}
data class Cancelled(@get:kotlin.jvm.JvmName("getStep") val step: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {}
}
data class StartSeekable_(@get:kotlin.jvm.JvmName("getAt") val at: kotlin.ULong) {
	fun debug(): kotlin.String
	companion object {}
}
data class DoubleArray_(@get:kotlin.jvm.JvmName("getLen") val len: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {}
}
data class NonZeros(@get:kotlin.jvm.JvmName("getU8-kotlin") val u8: rust2.std.NonZeroU8, @get:kotlin.jvm.JvmName("getU16-kotlin") val u16: rust2.std.NonZeroU16, @get:kotlin.jvm.JvmName("getU32-kotlin") val u32: rust2.std.NonZeroU32, @get:kotlin.jvm.JvmName("getU64-kotlin") val u64: rust2.std.NonZeroU64, @get:kotlin.jvm.JvmName("getUsize-kotlin") val usize: rust2.std.NonZeroUSize, @get:kotlin.jvm.JvmName("getI8-kotlin") val i8: rust2.std.NonZeroI8, @get:kotlin.jvm.JvmName("getI16-kotlin") val i16: rust2.std.NonZeroI16, @get:kotlin.jvm.JvmName("getI32-kotlin") val i32: rust2.std.NonZeroI32, @get:kotlin.jvm.JvmName("getI64-kotlin") val i64: rust2.std.NonZeroI64, @get:kotlin.jvm.JvmName("getIsize-kotlin") val isize: rust2.std.NonZeroISize) {
	fun debug(): kotlin.String
	companion object {}
}
data class A(@get:kotlin.jvm.JvmName("getB") val b: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {}
}
data class Qualifiers(val api: kotlin.Double, val kotlin: kotlin.Double) {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
data class Version(@get:kotlin.jvm.JvmName("getMajor") val major: kotlin.UShort, @get:kotlin.jvm.JvmName("getMinor") val minor: kotlin.UShort) : kotlin.Comparable<Version> {
	fun debug(): kotlin.String
	fun partialCompareTo(other: api.Version): kotlin.Int?
	override fun compareTo(other: api.Version): kotlin.Int
	companion object {}
}
data class Spot(@get:kotlin.jvm.JvmName("getX") val x: kotlin.UInt, @get:kotlin.jvm.JvmName("getY") val y: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(StringException::class) fun deserialize(deserializer: api.Json): api.Spot
	}
}
data class Deprecated(val on: kotlin.Boolean, @kotlin.Deprecated("") @get:kotlin.jvm.JvmName("getLower") val lower: kotlin.UInt, val deprecated: kotlin.Boolean) {
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Deprecated
	}
}
data class Dial(@get:kotlin.jvm.JvmName("getLevel") val level: kotlin.ULong, @kotlin.Deprecated("keep the `Dial` from before the turn") @get:kotlin.jvm.JvmName("getBefore") val before: kotlin.ULong) {
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("turn") @kotlin.jvm.Throws(ErrorException::class) fun turn(by: kotlin.ULong): api.Dial
	@kotlin.Deprecated("turn it by `LIMIT` with `Dial::turn`") fun max(): api.Dial
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Dial
	}
}
@kotlin.Deprecated("use `Dial`, whose 'level' is \"the same\" at \$0\nand past it") data class Knob(@get:kotlin.jvm.JvmName("getLevel") val level: kotlin.ULong) {
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("doubled") fun doubled(): kotlin.ULong
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Knob
	}
}
data class Walk(@get:kotlin.jvm.JvmName("getTaken") val taken: kotlin.UInt, val last: rust2.std.Str) {
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("step") fun step(n: kotlin.UInt, last: rust2.std.Arg<rust2.std.Str>): kotlin.Pair<api.Walk, kotlin.UInt>
	fun feed(text: Ref<Str>): kotlin.Pair<api.Walk, BorrowedStr>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Walk
	}
}
data class Cell(@get:kotlin.jvm.JvmName("getRow") val row: kotlin.UInt, @get:kotlin.jvm.JvmName("getCol") val col: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {}
}
data class Grid(val named: kotlin.collections.Map<rust2.std.Str, kotlin.UInt>, val cells: kotlin.collections.Map<api.Cell, kotlin.UInt>, val marked: kotlin.collections.Set<api.Cell>, val links: kotlin.collections.Map<kotlin.UInt, kotlin.collections.Set<kotlin.Pair<kotlin.UInt, kotlin.UInt>>>, val layers: kotlin.collections.List<kotlin.collections.Map<api.Cell, kotlin.UInt>>, val weights: kotlin.collections.Map<api.Cell, kotlin.Double>, val spare: kotlin.collections.Set<api.Cell>?, val layered: rust2.std.Option<kotlin.collections.Set<api.Cell>>?, val outcome: rust2.std.Result<kotlin.collections.Set<api.Cell>, rust2.std.Str>, val pair: kotlin.Pair<kotlin.UInt, kotlin.collections.Set<api.Cell>>, val path: kotlin.collections.List<api.Cell>, val marks: api.Marks) {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
data class Tagged(@get:kotlin.jvm.JvmName("getId") val id: kotlin.UInt, val label: rust2.std.Str) : kotlin.Comparable<Tagged>, rust2.std.Keyable {
	fun debug(): kotlin.String
	fun partialCompareTo(other: api.Tagged): kotlin.Int?
	override fun compareTo(other: api.Tagged): kotlin.Int
	@rust2.std.RuntimeApi override fun __keyClone(): kotlin.Any
	@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
	companion object {}
}
data class TaggedOuter(val tag: api.Tagged, @get:kotlin.jvm.JvmName("getCount") val count: kotlin.UInt) : rust2.std.Keyable {
	@rust2.std.RuntimeApi override fun __keyClone(): kotlin.Any
	@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
	companion object {}
}
data class PathEntry(val path: rust2.std.PathBuf, @get:kotlin.jvm.JvmName("getCount") val count: kotlin.UInt) : rust2.std.Keyable {
	@rust2.std.RuntimeApi override fun __keyClone(): kotlin.Any
	@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
	companion object {}
}
data class KeyFields(val paths: kotlin.collections.List<rust2.std.PathBuf>, val names: kotlin.collections.List<kotlin.Pair<rust2.std.PathBuf, kotlin.UInt>>, @get:kotlin.jvm.JvmName("getPoint") val point: kotlin.UIntArray, val tags: kotlin.collections.List<api.Tagged>, val address: rust2.std.SocketAddr, val bytes: rust2.std.Bytes, val elapsed: rust2.std.Duration) : rust2.std.Keyable {
	@rust2.std.RuntimeApi override fun __keyClone(): kotlin.Any
	@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {}
}
data class KeyRef(val key: api.CopyKey) : rust2.std.HandleBearing
class Word internal constructor() {
	companion object {
		@kotlin.jvm.JvmStatic fun fixed(): api.Word
	}
}
data class PolarPoint(@get:kotlin.jvm.JvmName("getTurns") val turns: kotlin.UByte, @get:kotlin.jvm.JvmName("getDistance") val distance: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {}
}
data class Polar_Turn(@get:kotlin.jvm.JvmName("getPart") val part: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {}
}
data class MacrosStreams(@get:kotlin.jvm.JvmName("getStdin") val stdin: kotlin.UByte, @get:kotlin.jvm.JvmName("getStdout") val stdout: kotlin.UByte, @get:kotlin.jvm.JvmName("getStderr") val stderr: kotlin.UByte, @get:kotlin.jvm.JvmName("getErrno") val errno: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {}
}
data class ClashTone(@get:kotlin.jvm.JvmName("getHz") val hz: kotlin.UShort) {
	fun debug(): kotlin.String
	companion object {}
}
data class ClashTone_(@get:kotlin.jvm.JvmName("getDb") val db: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {}
}
data class ClashSpan(@get:kotlin.jvm.JvmName("getWidth") val width: kotlin.UInt) {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("width") fun width(): kotlin.UInt
	fun toString_(): rust2.std.Str
	companion object {}
}
data class ClashAny(val typeUrl: rust2.std.Str) {
	fun debug(): kotlin.String
}
data class ClashBreak(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic val SP_: api.ClashBreak
		@kotlin.jvm.JvmStatic val SP: api.ClashBreak
	}
}
data class ClashMalformed(@get:kotlin.jvm.JvmName("getAt") val at: kotlin.UByte) {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("is") fun `is`(at: kotlin.UByte): kotlin.Boolean
	companion object {}
}
data class ClashDescribed(@get:kotlin.jvm.JvmName("getDescription") val description: kotlin.UByte, @get:kotlin.jvm.JvmName("getDebugDescription") val debugDescription: kotlin.UByte) {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
data class ClashErrno(val errno: kotlin.Int) {
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic val NULL: api.ClashErrno
	}
}
data class ClashEscaped(@get:kotlin.jvm.JvmName("getNew") val new: kotlin.UByte) {
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("delete_") fun delete_(new: kotlin.UByte, new2: kotlin.UByte): kotlin.UByte
	@kotlin.jvm.JvmName("delete") fun delete(): kotlin.UByte
	companion object {}
}
data class ClashUnderscored(@get:kotlin.jvm.JvmName("getNew_") val new_: kotlin.UByte, @get:kotlin.jvm.JvmName("getNew") val new: kotlin.UByte, @get:kotlin.jvm.JvmName("getDebug") val debug: kotlin.UByte, @get:kotlin.jvm.JvmName("getDefault") val default: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.ClashUnderscored
	}
}
data class TlsPolicyLifetime(@get:kotlin.jvm.JvmName("getSeconds") val seconds: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {}
}
class IoErrorKind internal constructor() : kotlin.Comparable<IoErrorKind> {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: api.IoErrorKind): kotlin.Int?
	override fun compareTo(other: api.IoErrorKind): kotlin.Int
}
data class Core(@get:kotlin.jvm.JvmName("getId") val id: kotlin.UInt) {
	companion object {}
}
data class Rung(@get:kotlin.jvm.JvmName("getN") val n: kotlin.ULong) : kotlin.Comparable<Rung> {
	fun debug(): kotlin.String
	fun partialCompareTo(other: api.Rung): kotlin.Int?
	override fun compareTo(other: api.Rung): kotlin.Int
	companion object {}
}
sealed class Choice {
	data object Empty : Choice()
	data class Picked(val _0: api.Mark) : Choice()
}
sealed class Array {
	data class U8x4(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : Array() {
		companion object {}
	}
}
sealed class Platform {
	data class Wasm(@get:kotlin.jvm.JvmName("getBits") val bits: kotlin.UInt) : Platform() {
		companion object {}
	}
	data class Native(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UInt) : Platform() {
		companion object {}
	}
}
sealed class Placement {
	data object Anywhere : Placement()
	data class Pinned(val _0: api.Core) : Placement()
}
enum class Shape(internal val value: Int) {
	CIRCLE(1),
	SQUARE(4);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("valueOf_") fun valueOf(name: rust2.std.Arg<rust2.std.Str>): api.Shape?
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<api.Shape>
		@kotlin.jvm.JvmStatic val BOTH: kotlin.collections.List<api.Shape>
	}
}
sealed class Event {
	data class Moved(val _0: api.Point) : Event()
	data class Named(val name: rust2.std.Str) : Event()
	data object Done : Event()
	fun debug(): kotlin.String
}
sealed class Clash {
	data class Point(val _0: api.Point) : Clash()
	data class Shape(val _0: api.Shape) : Clash()
	data class Event(val _0: api.Event) : Clash()
	data class Double(val _0: kotlin.Double) : Clash() {
		override fun equals(other: kotlin.Any?): kotlin.Boolean
		override fun hashCode(): kotlin.Int
	}
	data class Float(val _0: kotlin.Float) : Clash() {
		override fun equals(other: kotlin.Any?): kotlin.Boolean
		override fun hashCode(): kotlin.Int
	}
	data class String(val _0: rust2.std.Str) : Clash()
	data class Int(val _0: kotlin.Int) : Clash()
	data class Boolean(val _0: kotlin.Boolean) : Clash()
	data class Native(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UInt) : Clash() {
		companion object {}
	}
	data class Bytes(val _0: rust2.std.Bytes) : Clash()
	data object Any : Clash()
	data object Unit : Clash()
	data object Waker : Clash()
	data object Mut : Clash()
	data class Pair(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte, @get:kotlin.jvm.JvmName("get_1") val _1: kotlin.UByte) : Clash() {
		companion object {}
	}
	data class Stamp(val _0: kotlin.Long) : Clash()
	data class Moment(val _0: api.Moment) : Clash()
	fun debug(): kotlin.String
	fun point(): api.Point?
	fun bytes(): rust2.std.Bytes
	@kotlin.jvm.JvmName("reading") fun reading(kotlin: kotlin.UInt): api.Reading
	fun joined(lent: rust2.std.Arg<rust2.std.Bytes>, owned: rust2.std.Bytes, maybe: rust2.std.Bytes?): rust2.std.Bytes
	suspend fun tagged(tag: Ref<Str>): rust2.std.Str
	@kotlin.jvm.JvmName("stamp-kotlin") fun stamp(kotlin: kotlin.ULong): api.Stamp
	@kotlin.jvm.JvmName("moment") fun moment(kotlin: kotlin.ULong): api.Moment
	@kotlin.jvm.JvmName("describe") fun describe(text: rust2.std.Arg<rust2.std.Str>, n: kotlin.UInt, shape: api.Shape, out: RefMut<kotlin.UInt>): rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic fun of(value: kotlin.Double): api.Clash
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("listed") fun listed(java: kotlin.UIntArray, kotlin: RefMut<kotlin.UInt>): kotlin.collections.List<kotlin.UIntArray>
		@kotlin.jvm.JvmStatic suspend fun after(first: suspend () -> kotlin.Unit, kotlin: kotlin.Double): api.Clash
		@kotlin.jvm.JvmStatic fun at(api: api.Point): api.Clash
	}
}
sealed class Stage {
	data class Init(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UInt) : Stage() {
		companion object {}
	}
	data object Done : Stage()
	fun debug(): kotlin.String
}
sealed class Error {
	data class Underflow(@get:kotlin.jvm.JvmName("getBy") val by: kotlin.ULong) : Error() {
		companion object {}
	}
	data object Overflow : Error()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
enum class Status(internal val value: Int) {
	MOVED(0),
	KEPT(1);
	fun debug(): kotlin.String
	companion object {}
}
sealed class Badging {
	data object Blank : Badging()
	data class Badge(val _0: api.Badge) : Badging()
	fun badge(): api.Badge?
	fun onOwnThread(): kotlin.Boolean
	fun local(): api.Local
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Badging
	}
}
sealed class ByteItem {
	data object Empty : ByteItem()
	data class Data(val _0: rust2.std.Bytes) : ByteItem()
}
sealed class Labelled {
	data class Tagged(@get:kotlin.jvm.JvmName("getTag") val tag: kotlin.UInt) : Labelled() {
		companion object {}
	}
	data object Bare : Labelled()
	fun debug(): kotlin.String
}
enum class Family(internal open val value: Int) {
	NATIVE(0),
	WASM(1)
	fun debug(): kotlin.String
	companion object {}
}
enum class VecClashTone(internal val value: Int) {
	ERROR(0);
	fun debug(): kotlin.String
	companion object {}
}
sealed class B {
	data object One : B()
	data class Two(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : B() {
		companion object {}
	}
	fun debug(): kotlin.String
}
sealed class Builtin {
	data class Any(val _0: kotlin.IntArray) : Builtin() {
		override fun equals(other: kotlin.Any?): kotlin.Boolean
		override fun hashCode(): kotlin.Int
	}
	data class Boolean(val _0: kotlin.Double) : Builtin() {
		override fun equals(other: kotlin.Any?): kotlin.Boolean
		override fun hashCode(): kotlin.Int
	}
	data class Int(val _0: kotlin.Double) : Builtin() {
		override fun equals(other: kotlin.Any?): kotlin.Boolean
		override fun hashCode(): kotlin.Int
	}
	data class Native(val _0: kotlin.Double) : Builtin() {
		override fun equals(other: kotlin.Any?): kotlin.Boolean
		override fun hashCode(): kotlin.Int
	}
}
sealed class Rank : kotlin.Comparable<Rank> {
	data object Unranked : Rank()
	data class Ranked(@get:kotlin.jvm.JvmName("getCompare") val compare: kotlin.UByte, @get:kotlin.jvm.JvmName("getPartialCompare") val partialCompare: kotlin.UByte, @get:kotlin.jvm.JvmName("getCompareTo") val compareTo: kotlin.UByte, @get:kotlin.jvm.JvmName("getPartialCompareTo") val partialCompareTo: kotlin.UByte) : Rank() {
		companion object {}
	}
	fun debug(): kotlin.String
	fun partialCompareTo(other: api.Rank): kotlin.Int?
	override fun compareTo(other: api.Rank): kotlin.Int
}
enum class Tier(internal val value: Int) {
	LOW(0),
	HIGH(1),
	COMPARE_TO(2),
	PARTIAL_COMPARE_TO(3);
	fun debug(): kotlin.String
	fun partialCompareTo(other: api.Tier): kotlin.Int?
	companion object {}
}
sealed class Lamp {
	data object Off : Lamp()
	data class On(@get:kotlin.jvm.JvmName("getLevel") val level: kotlin.UByte) : Lamp() {
		companion object {}
	}
	fun debug(): kotlin.String
	fun toggle(): kotlin.Pair<api.Lamp, kotlin.Boolean>
}
sealed class Marks {
	data object Blank : Marks()
	data class Cells(val _0: kotlin.collections.Set<api.Cell>) : Marks()
	fun debug(): kotlin.String
}
sealed class TagChoice : rust2.std.Keyable {
	data class Left(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UInt) : TagChoice() {
		@rust2.std.RuntimeApi override fun __keyClone(): kotlin.Any
		@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
		companion object {}
	}
	data class Right(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UInt) : TagChoice() {
		@rust2.std.RuntimeApi override fun __keyClone(): kotlin.Any
		@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
		companion object {}
	}
}
enum class TagAlias(internal val value: Int) : rust2.std.Keyable {
	FIRST(7),
	SECOND(1);
	@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
	companion object {}
}
sealed class ClashCandidate {
	data object None : ClashCandidate()
	data class Match(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : ClashCandidate() {
		companion object {}
	}
	fun debug(): kotlin.String
}
enum class ClashLevel(internal val value: Int) {
	DEFAULT(0),
	DEBUG(1);
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("index") fun index(): kotlin.UByte
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.ClashLevel
	}
}
sealed class ClashTag {
	data class Application(@get:kotlin.jvm.JvmName("getNumber") val number: kotlin.UInt) : ClashTag() {
		companion object {}
	}
	data class Private(@get:kotlin.jvm.JvmName("getNumber") val number: kotlin.UInt) : ClashTag() {
		companion object {}
	}
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("number") fun number(): kotlin.UInt
}
enum class ClashOp(internal val value: Int) {
	DELETE_(0),
	DELETE(1);
	fun debug(): kotlin.String
	companion object {}
}
sealed class ClashChange {
	data class Set(@get:kotlin.jvm.JvmName("getNew_") val new_: kotlin.UByte, @get:kotlin.jvm.JvmName("getNew") val new: kotlin.UByte) : ClashChange() {
		companion object {}
	}
	data object Clear : ClashChange()
	fun debug(): kotlin.String
}
sealed class ClashTank {
	data class TOutput(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : ClashTank() {
		companion object {}
	}
	data object Empty : ClashTank()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic suspend fun <T> awaited(future: suspend () -> T): T
	}
}
sealed class ClashShift {
	data class Up(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : ClashShift() {
		companion object {}
	}
	data object Down : ClashShift()
	data class Tag(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : ClashShift() {
		companion object {}
	}
	fun debug(): kotlin.String
}
enum class Level(internal val value: Int) : rust2.std.Keyable {
	ERROR(0),
	WARN(1),
	INFO(2),
	DEBUG(3),
	TRACE(4);
	final override fun toString(): kotlin.String
	fun partialCompareTo(other: api.Level): kotlin.Int?
	@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
	companion object {}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BoardRef {
	fun ranked(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, api.Counter>>
	fun best(): api.Counter
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BoardRefMut : BoardRef {}
class BorrowedBoard internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Board>(_Native, ptr, len, node, epoch, lenders), BoardRef {}
class BorrowedBoardMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Board>(_Native, ptr, len, node, epoch, lenders), BoardRefMut {}
class Board internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BoardRefMut {
	override fun close()
	fun intoCounters(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, api.Counter>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(counters: kotlin.collections.List<kotlin.Pair<rust2.std.Str, api.Counter>>): api.Board
	}
}
class Tab internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	val ledgerGet: api.Ledger
	val labelGet: rust2.std.Str
}
class Receipt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): api.Receipt
	@kotlin.jvm.JvmName("count") fun count(): kotlin.UInt
}
class Draft internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun edited(): kotlin.Boolean
	fun describe(): rust2.std.Str
	@kotlin.jvm.JvmName("commit") fun commit(): kotlin.UInt
	val titleGet: rust2.std.Str
	fun titleSet(value: rust2.std.Str)
	@kotlin.jvm.JvmName("lines") fun lines(): kotlin.UInt
	fun write(line: rust2.std.Arg<rust2.std.Str>)
}
class FiledReceipt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): api.FiledReceipt
	@kotlin.jvm.JvmName("count") fun count(): kotlin.UInt
}
sealed interface RustString
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PadU16Ref {
	@kotlin.jvm.JvmName("tag") fun tag(): kotlin.UShort
	@kotlin.jvm.JvmName("title") fun title(): kotlin.UShort
	val titleGet: Ref<api.RustString>
	@kotlin.jvm.JvmName("lines") fun lines(): kotlin.UInt
	fun describe(): rust2.std.Str
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PadU16RefMut : PadU16Ref {}
class BorrowedPadU16 internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<PadU16>(_Native, ptr, len, node, epoch, lenders), PadU16Ref {}
class BorrowedPadU16Mut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<PadU16>(_Native, ptr, len, node, epoch, lenders), PadU16RefMut {}
class PadU16 internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, PadU16RefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic fun wide(): api.PadU16
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PadU8Ref {
	fun describe(): rust2.std.Str
	val titleGet: Ref<api.RustString>
	@kotlin.jvm.JvmName("lines") fun lines(): kotlin.UInt
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PadU8RefMut : PadU8Ref {}
class BorrowedPadU8 internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<PadU8>(_Native, ptr, len, node, epoch, lenders), PadU8Ref {}
class BorrowedPadU8Mut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<PadU8>(_Native, ptr, len, node, epoch, lenders), PadU8RefMut {}
class PadU8 internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, PadU8RefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic fun small(): api.PadU8
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LayeredRef {
	val titleGet: Ref<api.RustString>
	@kotlin.jvm.JvmName("lines") fun lines(): kotlin.UInt
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LayeredRefMut : LayeredRef {}
class BorrowedLayered internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Layered>(_Native, ptr, len, node, epoch, lenders), LayeredRef {}
class BorrowedLayeredMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Layered>(_Native, ptr, len, node, epoch, lenders), LayeredRefMut {}
class Layered internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, LayeredRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Layered
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MarkerRef {
	fun label(): rust2.std.Str
	fun x(): kotlin.Int
	val xGet: kotlin.Int
	val yGet: kotlin.Int
	fun offset(dx: kotlin.Int, dy: kotlin.Int): api.Point
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MarkerRefMut : MarkerRef {
	fun xSet(value: kotlin.Int)
	fun ySet(value: kotlin.Int)
}
class BorrowedMarker internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Marker>(_Native, ptr, len, node, epoch, lenders), MarkerRef {}
class BorrowedMarkerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Marker>(_Native, ptr, len, node, epoch, lenders), MarkerRefMut {}
class Marker internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MarkerRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(label: rust2.std.Arg<rust2.std.Str>, x: kotlin.Int, y: kotlin.Int): api.Marker
		@kotlin.jvm.JvmStatic fun y(): kotlin.Int
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BatchRef {
	@kotlin.jvm.JvmName("capacity-kotlin") fun capacity(): rust2.std.USize
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BatchRefMut : BatchRef {
	@kotlin.jvm.JvmName("push") fun push(v: kotlin.UInt): kotlin.Boolean
}
class BorrowedBatch internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Batch>(_Native, ptr, len, node, epoch, lenders), BatchRef {}
class BorrowedBatchMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Batch>(_Native, ptr, len, node, epoch, lenders), BatchRefMut {}
class Batch internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BatchRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Batch
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface Batch2Ref {
	@kotlin.jvm.JvmName("capacity-kotlin") fun capacity(): rust2.std.USize
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface Batch2RefMut : Batch2Ref {
	@kotlin.jvm.JvmName("push") fun push(v: kotlin.UInt): kotlin.Boolean
}
class BorrowedBatch2 internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Batch2>(_Native, ptr, len, node, epoch, lenders), Batch2Ref {}
class BorrowedBatch2Mut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Batch2>(_Native, ptr, len, node, epoch, lenders), Batch2RefMut {}
class Batch2 internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, Batch2RefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Batch2
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface WaiterRef {
	fun waker(): rust2.std.Waker
	fun context(): rust2.std.Waker
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface WaiterRefMut : WaiterRef {}
class BorrowedWaiter internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Waiter>(_Native, ptr, len, node, epoch, lenders), WaiterRef {}
class BorrowedWaiterMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Waiter>(_Native, ptr, len, node, epoch, lenders), WaiterRefMut {}
class Waiter internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, WaiterRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(waker: rust2.std.Waker): api.Waiter
		@kotlin.jvm.JvmStatic suspend fun pollFuture(future: suspend () -> kotlin.Unit)
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface FeedRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface FeedRefMut : FeedRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun next(): rust2.std.Bytes?
}
class BorrowedFeed internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Feed>(_Native, ptr, len, node, epoch, lenders), FeedRef {}
class BorrowedFeedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Feed>(_Native, ptr, len, node, epoch, lenders), FeedRefMut {}
class Feed internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, FeedRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<rust2.std.Bytes>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CountdownRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CountdownRefMut : CountdownRef {
	@kotlin.jvm.JvmName("next") suspend fun next(): kotlin.UInt?
}
class BorrowedCountdown internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Countdown>(_Native, ptr, len, node, epoch, lenders), CountdownRef {}
class BorrowedCountdownMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Countdown>(_Native, ptr, len, node, epoch, lenders), CountdownRefMut {}
class Countdown internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, CountdownRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<kotlin.UInt>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(from: kotlin.UInt): api.Countdown
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("told") fun told(from: kotlin.UInt, log: api.Log): api.Countdown
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RetiredRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RetiredRefMut : RetiredRef {
	@kotlin.Deprecated("count with `Countdown`") @kotlin.jvm.JvmName("next") suspend fun next(): kotlin.UInt?
}
class BorrowedRetired internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Retired>(_Native, ptr, len, node, epoch, lenders), RetiredRef {}
class BorrowedRetiredMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Retired>(_Native, ptr, len, node, epoch, lenders), RetiredRefMut {}
class Retired internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, RetiredRefMut {
	override fun close()
	@kotlin.Deprecated("count with `Countdown`") fun asFlow(): kotlinx.coroutines.flow.Flow<kotlin.UInt>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(from: kotlin.UInt): api.Retired
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface FolioRef {
	@get:kotlin.jvm.JvmName("getPageGet") val pageGet: kotlin.UShort
	val titleGet: rust2.std.Str
	val noteGet: rust2.std.Str?
	val haspGet: api.BorrowedHasp
	val dockGet: api.BorrowedHasp
	@kotlin.jvm.JvmName("seed") fun seed(): kotlin.UByte
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface FolioRefMut : FolioRef {
	@kotlin.jvm.JvmName("pageSet") fun pageSet(value: kotlin.UShort)
	fun titleSet(value: rust2.std.Str)
	fun noteSet(value: rust2.std.Str?)
	fun haspSet(value: api.Hasp)
}
class BorrowedFolio internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Folio>(_Native, ptr, len, node, epoch, lenders), FolioRef {}
class BorrowedFolioMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Folio>(_Native, ptr, len, node, epoch, lenders), FolioRefMut {}
class Folio internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, FolioRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(page: kotlin.UShort, title: rust2.std.Arg<rust2.std.Str>): api.Folio
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoorRef {
	val haspGet: api.BorrowedHasp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoorRefMut : MoorRef {
	fun reset()
}
class BorrowedMoor internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Moor>(_Native, ptr, len, node, epoch, lenders), MoorRef {}
class BorrowedMoorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Moor>(_Native, ptr, len, node, epoch, lenders), MoorRefMut {}
class Moor internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoorRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(set: kotlin.Boolean): api.Moor
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LoggerRef {
	fun write(line: rust2.std.Arg<rust2.std.Str>): kotlin.Boolean
	fun writeFromThread(line: rust2.std.Arg<rust2.std.Str>): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LoggerRefMut : LoggerRef {}
class BorrowedLogger internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Logger>(_Native, ptr, len, node, epoch, lenders), LoggerRef {}
class BorrowedLoggerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Logger>(_Native, ptr, len, node, epoch, lenders), LoggerRefMut {}
class Logger internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, LoggerRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(sink: api.Log): api.Logger
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface JournalRef {
	fun write(line: rust2.std.Arg<rust2.std.Str>): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface JournalRefMut : JournalRef {
	fun redirect(sink: api.Log)
}
class BorrowedJournal internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Journal>(_Native, ptr, len, node, epoch, lenders), JournalRef {}
class BorrowedJournalMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Journal>(_Native, ptr, len, node, epoch, lenders), JournalRefMut {}
class Journal internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, JournalRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(sink: api.Log): api.Journal
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface EpilogueRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface EpilogueRefMut : EpilogueRef {
	fun redirect(sink: api.Log)
}
class BorrowedEpilogue internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Epilogue>(_Native, ptr, len, node, epoch, lenders), EpilogueRef {}
class BorrowedEpilogueMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Epilogue>(_Native, ptr, len, node, epoch, lenders), EpilogueRefMut {}
class Epilogue internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, EpilogueRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(sink: api.Log, id: kotlin.UInt): api.Epilogue
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface WrappedRef {
	@get:kotlin.jvm.JvmName("getNGet") val nGet: kotlin.ULong
	val onGet: kotlin.Boolean
	@kotlin.jvm.JvmName("count") fun count(): kotlin.ULong
	@kotlin.jvm.JvmName("steps") fun steps(): kotlin.ULong
	@kotlin.jvm.JvmName("locals") fun locals(): kotlin.UInt
	@kotlin.jvm.JvmName("visit") fun visit(): kotlin.UInt
	fun again(): api.Plain
	fun againIfOn(): api.Plain?
	fun fields(): api.PlainFields
	fun state(): api.PlainState
	@kotlin.jvm.JvmName("beside") fun beside(text: rust2.std.Arg<rust2.std.Str>): kotlin.ULongArray
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface WrappedRefMut : WrappedRef {
	@kotlin.jvm.JvmName("nSet") fun nSet(value: kotlin.ULong)
	fun onSet(value: kotlin.Boolean)
	@kotlin.jvm.JvmName("recount") fun recount(n: kotlin.ULong)
}
class BorrowedWrapped internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Wrapped>(_Native, ptr, len, node, epoch, lenders), WrappedRef {}
class BorrowedWrappedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Wrapped>(_Native, ptr, len, node, epoch, lenders), WrappedRefMut {}
class Wrapped internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, WrappedRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(n: kotlin.ULong): api.Wrapped
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RelabeledRef {
	fun labeled(): api.BorrowedLabeled
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RelabeledRefMut : RelabeledRef {}
class BorrowedRelabeled internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Relabeled>(_Native, ptr, len, node, epoch, lenders), RelabeledRef {}
class BorrowedRelabeledMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Relabeled>(_Native, ptr, len, node, epoch, lenders), RelabeledRefMut {}
class Relabeled internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, RelabeledRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(label: rust2.std.Str): api.Relabeled
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BufferRef {
	fun zeroed(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BufferRefMut : BufferRef {
	fun blank()
}
class BorrowedBuffer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Buffer>(_Native, ptr, len, node, epoch, lenders), BufferRef {}
class BorrowedBufferMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Buffer>(_Native, ptr, len, node, epoch, lenders), BufferRefMut {}
class Buffer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BufferRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(len: kotlin.UInt): api.Buffer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LocalWaiterRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LocalWaiterRefMut : LocalWaiterRef {}
class BorrowedLocalWaiter internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<LocalWaiter>(_Native, ptr, len, node, epoch, lenders), LocalWaiterRef {}
class BorrowedLocalWaiterMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<LocalWaiter>(_Native, ptr, len, node, epoch, lenders), LocalWaiterRefMut {}
class LocalWaiter internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, LocalWaiterRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(waker: rust2.std.Waker): api.LocalWaiter
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("pollReady") suspend fun pollReady(n: kotlin.UInt): kotlin.UInt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RetryRef {
	@get:kotlin.jvm.JvmName("getLimitGet") val limitGet: kotlin.UInt?
	@get:kotlin.jvm.JvmName("getDelayGet") val delayGet: kotlin.UInt?
	@kotlin.jvm.JvmName("limit") fun limit(): kotlin.UInt
	@kotlin.jvm.JvmName("delay") fun delay(): kotlin.UInt
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RetryRefMut : RetryRef {
	@kotlin.jvm.JvmName("limitSet") fun limitSet(value: kotlin.UInt?)
	@kotlin.jvm.JvmName("delaySet") fun delaySet(value: kotlin.UInt?)
	@kotlin.jvm.JvmName("setLimit") fun setLimit(limit: kotlin.UInt)
}
class BorrowedRetry internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Retry>(_Native, ptr, len, node, epoch, lenders), RetryRef {}
class BorrowedRetryMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Retry>(_Native, ptr, len, node, epoch, lenders), RetryRefMut {}
class Retry internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, RetryRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(limit: kotlin.UInt?): api.Retry
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DigestRef {
	val sumGet: ArrayU8x4
	fun flipped(mask: ArrayU8x4): ArrayU8x4
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DigestRefMut : DigestRef {
	fun sumSet(value: ArrayU8x4)
}
class BorrowedDigest internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Digest>(_Native, ptr, len, node, epoch, lenders), DigestRef {}
class BorrowedDigestMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Digest>(_Native, ptr, len, node, epoch, lenders), DigestRefMut {}
class Digest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, DigestRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Digest
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CursorRef {
	@kotlin.jvm.JvmName("at") fun at(): kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CursorRefMut : CursorRef {}
class BorrowedCursor internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Cursor>(_Native, ptr, len, node, epoch, lenders), CursorRef {}
class BorrowedCursorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Cursor>(_Native, ptr, len, node, epoch, lenders), CursorRefMut {}
class Cursor internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, CursorRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OuterInnerU8Ref {
	@kotlin.jvm.JvmName("get") fun get(): kotlin.UByte
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OuterInnerU8RefMut : OuterInnerU8Ref {}
class BorrowedOuterInnerU8 internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<OuterInnerU8>(_Native, ptr, len, node, epoch, lenders), OuterInnerU8Ref {}
class BorrowedOuterInnerU8Mut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<OuterInnerU8>(_Native, ptr, len, node, epoch, lenders), OuterInnerU8RefMut {}
class OuterInnerU8 internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OuterInnerU8RefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: kotlin.UByte): api.OuterInnerU8
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SlotU32Ref {
	@get:kotlin.jvm.JvmName("getValueGet") val valueGet: kotlin.UInt
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SlotU32RefMut : SlotU32Ref {
	@kotlin.jvm.JvmName("valueSet") fun valueSet(value: kotlin.UInt)
}
class BorrowedSlotU32 internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<SlotU32>(_Native, ptr, len, node, epoch, lenders), SlotU32Ref {}
class BorrowedSlotU32Mut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<SlotU32>(_Native, ptr, len, node, epoch, lenders), SlotU32RefMut {}
class SlotU32 internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, SlotU32RefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: kotlin.UInt): api.SlotU32
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SlotU8Ref {
	@get:kotlin.jvm.JvmName("getValueGet") val valueGet: kotlin.UByte
	@kotlin.jvm.JvmName("value") fun value(): kotlin.UShort
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SlotU8RefMut : SlotU8Ref {
	@kotlin.jvm.JvmName("valueSet") fun valueSet(value: kotlin.UByte)
}
class BorrowedSlotU8 internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<SlotU8>(_Native, ptr, len, node, epoch, lenders), SlotU8Ref {}
class BorrowedSlotU8Mut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<SlotU8>(_Native, ptr, len, node, epoch, lenders), SlotU8RefMut {}
class SlotU8 internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, SlotU8RefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: kotlin.UByte): api.SlotU8
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ResolvingRef {
	val _0_get: api.TlsResolver
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ResolvingRefMut : ResolvingRef {
	fun _0_set(value: api.TlsResolver)
}
class BorrowedResolving internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Resolving>(_Native, ptr, len, node, epoch, lenders), ResolvingRef {}
class BorrowedResolvingMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Resolving>(_Native, ptr, len, node, epoch, lenders), ResolvingRefMut {}
class Resolving internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ResolvingRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(name: rust2.std.Arg<rust2.std.Str>): api.Resolving
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CodecsRef {
	val listGet: kotlin.collections.List<api.TlsCodec>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CodecsRefMut : CodecsRef {
	fun listSet(value: kotlin.collections.List<api.TlsCodec>)
	@kotlin.jvm.JvmName("ids") fun ids(): kotlin.UInt
}
class BorrowedCodecs internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Codecs>(_Native, ptr, len, node, epoch, lenders), CodecsRef {}
class BorrowedCodecsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Codecs>(_Native, ptr, len, node, epoch, lenders), CodecsRefMut {}
class Codecs internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, CodecsRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Codecs
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Codecs
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DerRef {
	fun shares(other: api.DerRef): kotlin.Boolean
	fun bytes(): rust2.std.Bytes
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DerRefMut : DerRef {}
class BorrowedDer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Der>(_Native, ptr, len, node, epoch, lenders), DerRef {}
class BorrowedDerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Der>(_Native, ptr, len, node, epoch, lenders), DerRefMut {}
class Der internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, DerRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic fun fromSlice(bytes: rust2.std.StaticBytes): api.Der
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface VerbosityRef {
	val levelGet: api.Level
	fun filter(): api.Level?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface VerbosityRefMut : VerbosityRef {
	fun levelSet(value: api.Level)
}
class BorrowedVerbosity internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Verbosity>(_Native, ptr, len, node, epoch, lenders), VerbosityRef {}
class BorrowedVerbosityMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Verbosity>(_Native, ptr, len, node, epoch, lenders), VerbosityRefMut {}
class Verbosity internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, VerbosityRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(level: api.Level): api.Verbosity
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SiteRef {
	val homeGet: api.BorrowedUrl
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SiteRefMut : SiteRef {
	fun homeSet(value: api.Url)
}
class BorrowedSite internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Site>(_Native, ptr, len, node, epoch, lenders), SiteRef {}
class BorrowedSiteMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Site>(_Native, ptr, len, node, epoch, lenders), SiteRefMut {}
class Site internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, SiteRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(home: api.Url): api.Site
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrailRef {
	fun points(): Ref<kotlin.collections.List<api.Point>>
	fun labels(): Ref<kotlin.collections.List<api.Label>>
	fun iter(): kotlin.collections.List<api.Point>
	fun names(): kotlin.collections.List<rust2.std.Str>
	fun beyond(x: kotlin.Int): kotlin.collections.List<api.Point>
	fun bytes(): rust2.std.Bytes
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrailRefMut : TrailRef {
	fun drain(): kotlin.collections.List<api.Label>
}
class BorrowedTrail internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Trail>(_Native, ptr, len, node, epoch, lenders), TrailRef {}
class BorrowedTrailMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Trail>(_Native, ptr, len, node, epoch, lenders), TrailRefMut {}
class Trail internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrailRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(points: rust2.std.Arg<kotlin.collections.List<api.Point>>, names: rust2.std.Arg<kotlin.collections.List<rust2.std.Str>>): api.Trail
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface WorkerRef {
	@kotlin.jvm.JvmName("id") fun id(): kotlin.UInt
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface WorkerRefMut : WorkerRef {}
class BorrowedWorker internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Worker>(_Native, ptr, len, node, epoch, lenders), WorkerRef {}
class BorrowedWorkerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Worker>(_Native, ptr, len, node, epoch, lenders), WorkerRefMut {}
class Worker internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, WorkerRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(id: kotlin.UInt): api.Worker
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HandleRef {
	@kotlin.jvm.JvmName("count") fun count(): kotlin.UInt
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HandleRefMut : HandleRef {}
class BorrowedHandle internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Handle>(_Native, ptr, len, node, epoch, lenders), HandleRef {}
class BorrowedHandleMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Handle>(_Native, ptr, len, node, epoch, lenders), HandleRefMut {}
class Handle internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HandleRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(count: kotlin.UInt): api.Handle
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("later") suspend fun later(count: kotlin.UInt): api.Handle
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HolderRef {
	@kotlin.Deprecated("use `Dial`, whose 'level' is \"the same\" at \$0\nand past it") @get:kotlin.jvm.JvmName("getLevelGet") val levelGet: kotlin.ULong
	@kotlin.Deprecated("use `Dial`, whose 'level' is \"the same\" at \$0\nand past it") @kotlin.jvm.JvmName("doubled") fun doubled(): kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HolderRefMut : HolderRef {}
class BorrowedHolder internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Holder>(_Native, ptr, len, node, epoch, lenders), HolderRef {}
class BorrowedHolderMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Holder>(_Native, ptr, len, node, epoch, lenders), HolderRefMut {}
class Holder internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HolderRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(level: kotlin.ULong): api.Holder
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TagRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TagRefMut : TagRef {
	fun tagged(n: RefMut<kotlin.UInt>, f: () -> rust2.std.Scalar): BorrowedStr
}
class BorrowedTag internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Tag>(_Native, ptr, len, node, epoch, lenders), TagRef {}
class BorrowedTagMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Tag>(_Native, ptr, len, node, epoch, lenders), TagRefMut {}
class Tag internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TagRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Tag
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Tag
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ShelfRef {
	val genreGet: BorrowedStr
	@kotlin.jvm.JvmName("book") fun book(at: kotlin.UInt): api.BorrowedBook
	fun label(): BorrowedStr
	fun find(title: rust2.std.Arg<rust2.std.Str>): api.BorrowedBook?
	fun firstTitle(): BorrowedStr?
	fun tuck(first: api.Leaf, second: api.Leaf): BorrowedStr
	fun titled(title: Ref<Str>): api.BorrowedBook
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ShelfRefMut : ShelfRef {
	fun add(book: api.Book)
	@kotlin.jvm.JvmName("bookMut") fun bookMut(at: kotlin.UInt): api.BorrowedBookMut
}
class BorrowedShelf internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Shelf>(_Native, ptr, len, node, epoch, lenders), ShelfRef {}
class BorrowedShelfMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Shelf>(_Native, ptr, len, node, epoch, lenders), ShelfRefMut {}
class Shelf internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ShelfRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(label: rust2.std.Arg<rust2.std.Str>): api.Shelf
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ScratchRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ScratchRefMut : ScratchRef {
	fun bytesMut(): BorrowedBytesMut
	fun textMut(): BorrowedStrMut
	fun partsMut(): kotlin.Pair<BorrowedBytesMut?, BorrowedStrMut?>
	fun bytesPast(mark: Ref<Str>): BorrowedBytesMut
	fun textPast(mark: Ref<Str>): BorrowedStrMut?
}
class BorrowedScratch internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Scratch>(_Native, ptr, len, node, epoch, lenders), ScratchRef {}
class BorrowedScratchMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Scratch>(_Native, ptr, len, node, epoch, lenders), ScratchRefMut {}
class Scratch internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ScratchRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(text: rust2.std.Arg<rust2.std.Str>): api.Scratch
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LeafRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LeafRefMut : LeafRef {}
class BorrowedLeaf internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Leaf>(_Native, ptr, len, node, epoch, lenders), LeafRef {}
class BorrowedLeafMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Leaf>(_Native, ptr, len, node, epoch, lenders), LeafRefMut {}
class Leaf internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, LeafRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(name: rust2.std.Arg<rust2.std.Str>): api.Leaf
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SatchelRef {
	val bookGet: api.Book
	@kotlin.jvm.JvmName("seed") fun seed(): kotlin.UByte
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SatchelRefMut : SatchelRef {
	fun bookSet(value: api.Book)
}
class BorrowedSatchel internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Satchel>(_Native, ptr, len, node, epoch, lenders), SatchelRef {}
class BorrowedSatchelMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Satchel>(_Native, ptr, len, node, epoch, lenders), SatchelRefMut {}
class Satchel internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, SatchelRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(book: api.Book): api.Satchel
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KeyIndexRef {
	fun contains(key: api.KeyRef_): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KeyIndexRefMut : KeyIndexRef {}
class BorrowedKeyIndex internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<KeyIndex>(_Native, ptr, len, node, epoch, lenders), KeyIndexRef {}
class BorrowedKeyIndexMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<KeyIndex>(_Native, ptr, len, node, epoch, lenders), KeyIndexRefMut {}
class KeyIndex internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, KeyIndexRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(keys: kotlin.collections.Set<api.Key>): api.KeyIndex
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LexiconRef {
	fun words(): kotlin.collections.List<rust2.std.Str>
	fun cows(): kotlin.collections.List<rust2.std.Str>
	fun lent(): kotlin.collections.List<rust2.std.Str>
	@kotlin.jvm.JvmName("either") fun either(n: kotlin.UInt): rust2.std.Result<rust2.std.Str, rust2.std.Str>?
	fun last(): rust2.std.Str?
	fun boxed(): rust2.std.Str
	fun bytes(): kotlin.collections.List<rust2.std.Bytes>
	fun pairs(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, rust2.std.Str>>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LexiconRefMut : LexiconRef {}
class BorrowedLexicon internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Lexicon>(_Native, ptr, len, node, epoch, lenders), LexiconRef {}
class BorrowedLexiconMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Lexicon>(_Native, ptr, len, node, epoch, lenders), LexiconRefMut {}
class Lexicon internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, LexiconRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Lexicon
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Lexicon
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AreaRef {
	fun clone(): Area
	fun size(): api.Size
	@kotlin.jvm.JvmName("pixels") fun pixels(): kotlin.ULong
	@kotlin.jvm.JvmName("scaledPoint") fun scaledPoint(by: api.Point): kotlin.ULong
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AreaRefMut : AreaRef {}
class BorrowedArea internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Area>(_Native, ptr, len, node, epoch, lenders), AreaRef {
	override fun debug(): kotlin.String
}
class BorrowedAreaMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Area>(_Native, ptr, len, node, epoch, lenders), AreaRefMut {
	override fun debug(): kotlin.String
}
class Area internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AreaRefMut {
	override fun close()
	override fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(size: api.Size): api.Area
	}
}
data class Tuple2<T1, T2>(val first: T1, val second: T2) : rust2.std.Keyable {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@rust2.std.RuntimeApi override fun __keyClone(): kotlin.Any
	@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CounterRef {
	fun clone(): Counter
	@kotlin.jvm.JvmName("get") fun get(): kotlin.ULong
	@kotlin.jvm.JvmName("offset") fun offset(handle: kotlin.ULong, h: kotlin.ULong): kotlin.ULong
	fun name(): BorrowedStr
	fun edited(): kotlin.Boolean
	@kotlin.jvm.JvmName("plus") fun plus(other: api.Counter?): kotlin.ULong
	@kotlin.jvm.JvmName("clamped") fun clamped(low: api.Counter?, high: api.Counter?): kotlin.ULong
	@kotlin.jvm.JvmName("plusLater") suspend fun plusLater(other: api.Counter?): kotlin.ULong
	fun addTo(other: api.Counter?): kotlin.Boolean
	fun `is`(name: rust2.std.Arg<rust2.std.Str>): kotlin.Boolean
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CounterRefMut : CounterRef {
	@kotlin.jvm.JvmName("add") @kotlin.jvm.Throws(ErrorException::class) fun add(n: kotlin.ULong): kotlin.ULong
	@kotlin.jvm.JvmName("sub") @kotlin.jvm.Throws(ErrorException::class) fun sub(n: kotlin.ULong): kotlin.ULong
	fun rename(name: rust2.std.Str)
}
class BorrowedCounter internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Counter>(_Native, ptr, len, node, epoch, lenders), CounterRef {
	override fun debug(): kotlin.String
}
class BorrowedCounterMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Counter>(_Native, ptr, len, node, epoch, lenders), CounterRefMut {
	override fun debug(): kotlin.String
}
class Counter internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, CounterRefMut {
	override fun close()
	override fun debug(): kotlin.String
	@kotlin.jvm.JvmName("intoSum") fun intoSum(close: kotlin.ULong): kotlin.ULong
	fun intoLabel(at: api.Point?): api.Label
	@kotlin.jvm.JvmName("split") fun split(at: kotlin.ULong): kotlin.Pair<api.Counter, api.Counter>
	fun halves(): api.Tuple2<api.Counter, kotlin.UIntArray>
	fun halvesListed(): api.Tuple2<api.Counter, kotlin.UIntArray>
	@kotlin.jvm.JvmName("plusIfString") @kotlin.jvm.Throws(StringException::class) fun plusIfString(n: kotlin.ULong, `object`: kotlin.Any?): kotlin.ULong
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Counter
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(name: rust2.std.Arg<rust2.std.Str>, start: kotlin.ULong): api.Counter
		@kotlin.jvm.JvmStatic fun seededPoint(name: rust2.std.Arg<rust2.std.Str>, from: api.Point): api.Counter
		@kotlin.jvm.JvmStatic fun seededCounter(name: rust2.std.Arg<rust2.std.Str>, from: api.CounterRef): api.Counter
		@kotlin.jvm.JvmStatic fun seededSize(name: rust2.std.Arg<rust2.std.Str>, from: api.Size): api.Counter
		@kotlin.jvm.JvmStatic fun seededWrapU32(name: rust2.std.Arg<rust2.std.Str>, from: api.WrapU32): api.Counter
		@kotlin.jvm.JvmStatic fun seededPolarPoint(name: rust2.std.Arg<rust2.std.Str>, from: api.PolarPoint): api.Counter
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MeterRef {
	@kotlin.jvm.JvmName("add") fun add(n: kotlin.ULong): kotlin.ULong
	@kotlin.jvm.JvmName("count") fun count(): kotlin.ULong
	@kotlin.jvm.JvmName("sumLater") suspend fun sumLater(other: api.MeterRef): kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MeterRefMut : MeterRef {
	fun reset()
}
class BorrowedMeter internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Meter>(_Native, ptr, len, node, epoch, lenders), MeterRef {}
class BorrowedMeterMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Meter>(_Native, ptr, len, node, epoch, lenders), MeterRefMut {}
class Meter internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MeterRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Meter
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MetersRef {
	val lastGet: api.BorrowedMeter
	val spareGet: api.BorrowedMeter?
	fun first(): api.BorrowedMeter
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MetersRefMut : MetersRef {
	fun lastSet(value: api.Meter)
	fun spareSet(value: api.Meter?)
	fun clear()
}
class BorrowedMeters internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Meters>(_Native, ptr, len, node, epoch, lenders), MetersRef {}
class BorrowedMetersMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Meters>(_Native, ptr, len, node, epoch, lenders), MetersRefMut {}
class Meters internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MetersRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Meters
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Meters
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RegistryRef {
	val firstGet: api.BorrowedCounter
	fun last(): api.BorrowedCounter?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RegistryRefMut : RegistryRef {
	fun firstSet(value: api.Counter)
	fun push(counter: api.Counter)
	fun edit(edit: (api.Counter) -> kotlin.Boolean): kotlin.Boolean
}
class BorrowedRegistry internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Registry>(_Native, ptr, len, node, epoch, lenders), RegistryRef {}
class BorrowedRegistryMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Registry>(_Native, ptr, len, node, epoch, lenders), RegistryRefMut {}
class Registry internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, RegistryRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Registry
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(first: api.Counter): api.Registry
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LedgerRef {
	@kotlin.jvm.JvmName("published") fun published(): kotlin.UInt
	fun title(): rust2.std.Str
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LedgerRefMut : LedgerRef {
	fun seal()
}
class BorrowedLedger internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Ledger>(_Native, ptr, len, node, epoch, lenders), LedgerRef {}
class BorrowedLedgerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Ledger>(_Native, ptr, len, node, epoch, lenders), LedgerRefMut {}
class Ledger internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, LedgerRefMut {
	override fun close()
	@kotlin.jvm.Throws(ErrorException::class) fun edit(): api.Draft
	fun receipt(): api.Receipt
	fun noted(): api.Receipt
	fun fileReceipt(item: api.Receipt): api.FiledReceipt
	fun tab(): api.Tab
	fun slip(): api.Slip
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Ledger
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Ledger
	}
}
class Slip internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): api.Slip
	val receiptGet: api.Receipt
	fun receiptSet(value: api.Receipt)
	val globalGet: api.Receipt
	fun globalSet(value: api.Receipt)
	@kotlin.jvm.JvmName("count") fun count(): kotlin.UInt
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SheetRef {
	fun clone(): Sheet
	val titleGet: Ref<api.RustString>
	@kotlin.jvm.JvmName("lines") fun lines(): kotlin.UInt
	fun describe(): rust2.std.Str
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SheetRefMut : SheetRef {
	fun titleSet(value: rust2.std.Str)
	fun write(line: rust2.std.Arg<rust2.std.Str>)
}
class BorrowedSheet internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Sheet>(_Native, ptr, len, node, epoch, lenders), SheetRef {
	override fun debug(): kotlin.String
}
class BorrowedSheetMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Sheet>(_Native, ptr, len, node, epoch, lenders), SheetRefMut {
	override fun debug(): kotlin.String
}
class Sheet internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, SheetRefMut {
	override fun close()
	override fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Sheet
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Sheet
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface NameRef {
	fun clone(): Name
	fun asStr(): BorrowedStr
	fun join(other: api.NameRef): api.Name
	fun shares(other: api.NameRef): kotlin.Boolean
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface NameRefMut : NameRef {
	fun rename(text: rust2.std.Str)
}
class BorrowedName internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Name>(_Native, ptr, len, node, epoch, lenders), NameRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedNameMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Name>(_Native, ptr, len, node, epoch, lenders), NameRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class Name internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, NameRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic fun owned(text: rust2.std.Str): api.Name
		@kotlin.jvm.JvmStatic fun borrowed(text: rust2.std.StaticStr): api.Name
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ChannelRef {
	fun clone(): Channel
	fun send(payload: rust2.std.Bytes)
	suspend fun recv(): rust2.std.Bytes
	fun notify(waker: rust2.std.Waker)
	suspend fun sendLater(payload: rust2.std.Bytes)
	suspend fun tagged(tag: Ref<Str>): rust2.std.Str
	@kotlin.jvm.JvmName("itemized-kotlin") suspend fun itemized(items: kotlin.UIntArray?): rust2.std.USize
	suspend fun pollTake(): rust2.std.Bytes
	fun listen(cx: rust2.std.Waker)
	suspend fun recvSized(): kotlin.Pair<rust2.std.Bytes, rust2.std.USize>
	@kotlin.jvm.Throws(ErrorException::class) suspend fun recvNonempty(): rust2.std.Bytes
	fun feed(): api.Feed
	fun sendFromThread(payload: rust2.std.Bytes)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ChannelRefMut : ChannelRef {
	fun clear()
	@kotlin.jvm.JvmName("pollMeasure-kotlin") @kotlin.jvm.Throws(ErrorException::class) suspend fun pollMeasure(extra: rust2.std.USize): rust2.std.USize
}
class BorrowedChannel internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Channel>(_Native, ptr, len, node, epoch, lenders), ChannelRef {}
class BorrowedChannelMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Channel>(_Native, ptr, len, node, epoch, lenders), ChannelRefMut {}
class Channel internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ChannelRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Channel
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Channel
	}
}
class Gap internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): api.Gap
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("sum") fun sum(): kotlin.ULong
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(wide: kotlin.ULong, narrow: kotlin.UByte): api.Gap
	}
}
class Berth internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): api.Berth
	@kotlin.jvm.JvmName("at") fun at(): kotlin.UInt?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(at: kotlin.UInt?): api.Berth
	}
}
class Mark internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): api.Mark
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("count") fun count(): kotlin.ULong
	@kotlin.jvm.JvmName("add") fun add(by: kotlin.ULong)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("of") fun of(count: kotlin.ULong): api.Mark
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HaspRef {
	fun set(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HaspRefMut : HaspRef {}
class BorrowedHasp internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Hasp>(_Native, ptr, len, node, epoch, lenders), HaspRef {}
class BorrowedHaspMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Hasp>(_Native, ptr, len, node, epoch, lenders), HaspRefMut {}
class Hasp internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HaspRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Hasp
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MessageRef {
	fun clone(): Message
	@get:kotlin.jvm.JvmName("getStampGet") val stampGet: api.Stamp?
	val payloadGet: BorrowedBytes
	fun sent(): kotlin.Boolean
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MessageRefMut : MessageRef {
	@kotlin.jvm.JvmName("stampSet") fun stampSet(value: api.Stamp?)
	fun payloadSet(value: rust2.std.Bytes)
}
class BorrowedMessage internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Message>(_Native, ptr, len, node, epoch, lenders), MessageRef {
	override fun debug(): kotlin.String
}
class BorrowedMessageMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Message>(_Native, ptr, len, node, epoch, lenders), MessageRefMut {
	override fun debug(): kotlin.String
}
class Message internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MessageRefMut {
	override fun close()
	override fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(stamp: api.Stamp?, payload: rust2.std.Bytes): api.Message
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface NodeRef {
	@get:kotlin.jvm.JvmName("getValueGet") val valueGet: kotlin.ULong
	val nextGet: api.BorrowedNode?
	@kotlin.jvm.JvmName("sum") fun sum(): kotlin.ULong
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface NodeRefMut : NodeRef {
	@kotlin.jvm.JvmName("valueSet") fun valueSet(value: kotlin.ULong)
	fun nextSet(value: api.Node?)
	@kotlin.jvm.JvmName("push") fun push(value: kotlin.ULong)
}
class BorrowedNode internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Node>(_Native, ptr, len, node, epoch, lenders), NodeRef {
	override fun debug(): kotlin.String
}
class BorrowedNodeMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Node>(_Native, ptr, len, node, epoch, lenders), NodeRefMut {
	override fun debug(): kotlin.String
}
class Node internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, NodeRefMut {
	override fun close()
	override fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: kotlin.ULong, next: api.Node?): api.Node
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TallyRef {
	@kotlin.jvm.JvmName("bump") fun bump(): kotlin.UInt
	@kotlin.jvm.JvmName("holdDropping") fun holdDropping(log: api.Log, barrier: api.BarrierRef): kotlin.UInt
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TallyRefMut : TallyRef {}
class BorrowedTally internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Tally>(_Native, ptr, len, node, epoch, lenders), TallyRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedTallyMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Tally>(_Native, ptr, len, node, epoch, lenders), TallyRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class Tally internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TallyRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("bumpLater") suspend fun bumpLater(): kotlin.UInt
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Tally
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Tally
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TalliesRef {
	fun first(): api.BorrowedTally
	fun meters(): api.BorrowedMeters
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TalliesRefMut : TalliesRef {}
class BorrowedTallies internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Tallies>(_Native, ptr, len, node, epoch, lenders), TalliesRef {}
class BorrowedTalliesMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Tallies>(_Native, ptr, len, node, epoch, lenders), TalliesRefMut {}
class Tallies internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TalliesRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Tallies
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Tallies
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LocalRef {
	fun clone(): Local
	fun view(): api.BorrowedLocal
	@kotlin.jvm.JvmName("bump") fun bump(): kotlin.UInt
	fun share(): api.Local
	@kotlin.jvm.JvmName("visit") fun visit(f: () -> kotlin.UInt): kotlin.UInt
	@kotlin.jvm.JvmName("threadNumber") fun threadNumber(): kotlin.ULong
	fun onOwnThread(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LocalRefMut : LocalRef {
	fun viewMut(): api.BorrowedLocalMut
}
class BorrowedLocal internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Local>(_Native, ptr, len, node, epoch, lenders), LocalRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
class BorrowedLocalMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Local>(_Native, ptr, len, node, epoch, lenders), LocalRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
class Local internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, LocalRefMut {
	override fun close()
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("later") suspend fun later(): kotlin.UInt
	@kotlin.jvm.JvmName("pollCount") suspend fun pollCount(): kotlin.UInt
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Local
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Local
	}
}
class Badge internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): api.Badge
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun onOwnThread(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Badge
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface FudgedRef {
	fun clone(): Fudged
	@kotlin.jvm.JvmName("n") fun n(): kotlin.ULong
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface FudgedRefMut : FudgedRef {}
class BorrowedFudged internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Fudged>(_Native, ptr, len, node, epoch, lenders), FudgedRef {
	override fun debug(): kotlin.String
}
class BorrowedFudgedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Fudged>(_Native, ptr, len, node, epoch, lenders), FudgedRefMut {
	override fun debug(): kotlin.String
}
class Fudged internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, FudgedRefMut {
	override fun close()
	override fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(n: kotlin.ULong): api.Fudged
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PlainRef {
	@get:kotlin.jvm.JvmName("getNGet") val nGet: kotlin.ULong
	val onGet: kotlin.Boolean
	@kotlin.jvm.JvmName("count") fun count(): kotlin.ULong
	@kotlin.jvm.JvmName("steps") fun steps(): kotlin.ULong
	@kotlin.jvm.JvmName("locals") fun locals(): kotlin.UInt
	@kotlin.jvm.JvmName("visit") fun visit(): kotlin.UInt
	fun again(): api.Plain
	fun againIfOn(): api.Plain?
	fun fields(): api.PlainFields
	fun state(): api.PlainState
	@kotlin.jvm.JvmName("beside") fun beside(text: rust2.std.Arg<rust2.std.Str>): kotlin.ULongArray
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PlainRefMut : PlainRef {
	@kotlin.jvm.JvmName("nSet") fun nSet(value: kotlin.ULong)
	fun onSet(value: kotlin.Boolean)
	@kotlin.jvm.JvmName("recount") fun recount(n: kotlin.ULong)
}
class BorrowedPlain internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Plain>(_Native, ptr, len, node, epoch, lenders), PlainRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedPlainMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Plain>(_Native, ptr, len, node, epoch, lenders), PlainRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class Plain internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, PlainRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(n: kotlin.ULong, on: kotlin.Boolean): api.Plain
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PlainStateRef {
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PlainStateRefMut : PlainStateRef {}
class BorrowedPlainState internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<PlainState>(_Native, ptr, len, node, epoch, lenders), PlainStateRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedPlainStateMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<PlainState>(_Native, ptr, len, node, epoch, lenders), PlainStateRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class PlainState internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, PlainStateRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LabeledRef {
	fun label(): BorrowedStr
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LabeledRefMut : LabeledRef {}
class BorrowedLabeled internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Labeled>(_Native, ptr, len, node, epoch, lenders), LabeledRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedLabeledMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Labeled>(_Native, ptr, len, node, epoch, lenders), LabeledRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class Labeled internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, LabeledRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(label: rust2.std.Str): api.Labeled
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GaugeRef {
	fun clone(): Gauge
	@kotlin.jvm.JvmName("set") fun set(level: kotlin.ULong)
	@kotlin.jvm.JvmName("level") fun level(): kotlin.ULong
	@kotlin.jvm.JvmName("later") suspend fun later(): kotlin.ULong
	@kotlin.jvm.JvmName("reaches") suspend fun reaches(`this`: kotlin.ULong): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GaugeRefMut : GaugeRef {}
class BorrowedGauge internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Gauge>(_Native, ptr, len, node, epoch, lenders), GaugeRef {}
class BorrowedGaugeMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Gauge>(_Native, ptr, len, node, epoch, lenders), GaugeRefMut {}
class Gauge internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, GaugeRefMut {
	override fun close()
	@kotlin.jvm.JvmName("intoLevel") fun intoLevel(): kotlin.ULong
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(level: kotlin.ULong): api.Gauge
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LatchRef {
	fun clone(): Latch
	@kotlin.jvm.JvmName("set") fun set(value: kotlin.UInt): kotlin.Boolean
	@kotlin.jvm.JvmName("get") fun get(): kotlin.UInt?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LatchRefMut : LatchRef {}
class BorrowedLatch internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Latch>(_Native, ptr, len, node, epoch, lenders), LatchRef {}
class BorrowedLatchMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Latch>(_Native, ptr, len, node, epoch, lenders), LatchRefMut {}
class Latch internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, LatchRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Latch
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokenRef {
	fun clone(): Token
	@get:kotlin.jvm.JvmName("getIdGet") val idGet: kotlin.UInt
	fun twice(): kotlin.collections.List<api.Token>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokenRefMut : TokenRef {
	@kotlin.jvm.JvmName("idSet") fun idSet(value: kotlin.UInt)
}
class BorrowedToken internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Token>(_Native, ptr, len, node, epoch, lenders), TokenRef {}
class BorrowedTokenMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Token>(_Native, ptr, len, node, epoch, lenders), TokenRefMut {}
class Token internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokenRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(id: kotlin.UInt): api.Token
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StackRef {
	@kotlin.jvm.JvmName("depth-kotlin") fun depth(): rust2.std.USize
	@kotlin.jvm.JvmName("depthPastPoint") fun depthPastPoint(from: api.Point): kotlin.ULong
	@kotlin.jvm.JvmName("depthPastCounter") fun depthPastCounter(from: api.CounterRef): kotlin.ULong
	@kotlin.jvm.JvmName("depthPastSize") fun depthPastSize(from: api.Size): kotlin.ULong
	@kotlin.jvm.JvmName("depthPastWrapU32") fun depthPastWrapU32(from: api.WrapU32): kotlin.ULong
	@kotlin.jvm.JvmName("depthPastPolarPoint") fun depthPastPolarPoint(from: api.PolarPoint): kotlin.ULong
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StackRefMut : StackRef {
	fun push(item: api.Counter)
	fun pop(): api.Counter?
}
class BorrowedStack internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Stack>(_Native, ptr, len, node, epoch, lenders), StackRef {
	override fun debug(): kotlin.String
}
class BorrowedStackMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Stack>(_Native, ptr, len, node, epoch, lenders), StackRefMut {
	override fun debug(): kotlin.String
}
class Stack internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StackRefMut {
	override fun close()
	override fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Stack
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Stack
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RefusalRef {
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RefusalRefMut : RefusalRef {}
class BorrowedRefusal internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Refusal>(_Native, ptr, len, node, epoch, lenders), RefusalRef {
	override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
class BorrowedRefusalMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Refusal>(_Native, ptr, len, node, epoch, lenders), RefusalRefMut {
	override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
class Refusal internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, RefusalRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface FaultRef {
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface FaultRefMut : FaultRef {}
class BorrowedFault internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Fault>(_Native, ptr, len, node, epoch, lenders), FaultRef {
	override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
class BorrowedFaultMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Fault>(_Native, ptr, len, node, epoch, lenders), FaultRefMut {
	override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
class Fault internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, FaultRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CRef {
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CRefMut : CRef {}
class BorrowedC internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<C>(_Native, ptr, len, node, epoch, lenders), CRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedCMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<C>(_Native, ptr, len, node, epoch, lenders), CRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class C internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, CRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: kotlin.UByte): api.C
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface QuantityRef {
	fun partialCompareTo(other: QuantityRef): kotlin.Int?
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface QuantityRefMut : QuantityRef {}
class BorrowedQuantity internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Quantity>(_Native, ptr, len, node, epoch, lenders), QuantityRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedQuantityMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Quantity>(_Native, ptr, len, node, epoch, lenders), QuantityRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class Quantity internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, QuantityRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") fun new(value: kotlin.Long, unit: rust2.std.Scalar): api.Quantity
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PassRef : kotlin.Comparable<PassRef> {
	fun partialCompareTo(other: PassRef): kotlin.Int?
	override fun compareTo(other: PassRef): kotlin.Int
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PassRefMut : PassRef {}
class BorrowedPass internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Pass>(_Native, ptr, len, node, epoch, lenders), PassRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedPassMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Pass>(_Native, ptr, len, node, epoch, lenders), PassRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class Pass internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, PassRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("redeem") fun redeem(): kotlin.UInt
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(number: kotlin.UInt): api.Pass
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KeyRef_ {
	fun clone(): Key
	@kotlin.jvm.JvmName("hashOf") fun hashOf(): kotlin.ULong
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KeyRefMut : KeyRef_ {}
class BorrowedKey internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Key>(_Native, ptr, len, node, epoch, lenders), KeyRef_ {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedKeyMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Key>(_Native, ptr, len, node, epoch, lenders), KeyRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class Key internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, KeyRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(name: rust2.std.Arg<rust2.std.Str>): api.Key
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PinboardRef {
	fun post(text: rust2.std.Arg<rust2.std.Str>)
	fun posts(): rust2.std.Str
	fun takePosts(): rust2.std.Str
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PinboardRefMut : PinboardRef {
	fun clear()
}
class BorrowedPinboard internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Pinboard>(_Native, ptr, len, node, epoch, lenders), PinboardRef {
	override fun debug(): kotlin.String
}
class BorrowedPinboardMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Pinboard>(_Native, ptr, len, node, epoch, lenders), PinboardRefMut {
	override fun debug(): kotlin.String
}
class Pinboard internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, PinboardRefMut {
	override fun close()
	override fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Pinboard
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Pinboard
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BookRef {
	fun clone(): Book
	fun title(): BorrowedStr
	@kotlin.jvm.JvmName("pages") fun pages(): kotlin.UInt
	fun same(other: api.BookRef): kotlin.Boolean
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BookRefMut : BookRef {
	fun retitle(title: rust2.std.Arg<rust2.std.Str>)
}
class BorrowedBook internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Book>(_Native, ptr, len, node, epoch, lenders), BookRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedBookMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Book>(_Native, ptr, len, node, epoch, lenders), BookRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class Book internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BookRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(title: rust2.std.Arg<rust2.std.Str>, pages: kotlin.UInt): api.Book
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface UniqueKeyRef : kotlin.Comparable<UniqueKeyRef> {
	fun partialCompareTo(other: UniqueKeyRef): kotlin.Int?
	override fun compareTo(other: UniqueKeyRef): kotlin.Int
	fun name(): rust2.std.Str
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface UniqueKeyRefMut : UniqueKeyRef {}
class BorrowedUniqueKey internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<UniqueKey>(_Native, ptr, len, node, epoch, lenders), UniqueKeyRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
class BorrowedUniqueKeyMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<UniqueKey>(_Native, ptr, len, node, epoch, lenders), UniqueKeyRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
class UniqueKey internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, UniqueKeyRefMut {
	override fun close()
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(name: rust2.std.Str): api.UniqueKey
	}
}
class CopyKey internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): api.CopyKey
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(id: kotlin.UInt): api.CopyKey
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KeyBagRef {
	val keyGet: api.BorrowedKey
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KeyBagRefMut : KeyBagRef {
	fun keySet(value: api.Key)
}
class BorrowedKeyBag internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<KeyBag>(_Native, ptr, len, node, epoch, lenders), KeyBagRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
class BorrowedKeyBagMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<KeyBag>(_Native, ptr, len, node, epoch, lenders), KeyBagRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
class KeyBag internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, KeyBagRefMut {
	override fun close()
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(key: api.Key): api.KeyBag
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClashSeedRef {
	@kotlin.jvm.JvmName("value") fun value(): kotlin.UInt
	fun bool(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClashSeedRefMut : ClashSeedRef {}
class BorrowedClashSeed internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<ClashSeed>(_Native, ptr, len, node, epoch, lenders), ClashSeedRef {}
class BorrowedClashSeedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<ClashSeed>(_Native, ptr, len, node, epoch, lenders), ClashSeedRefMut {}
class ClashSeed internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClashSeedRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.ClashSeed
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default__") fun default_(): api.ClashSeed
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClashEmptyStringRef {
	fun isEmpty(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClashEmptyStringRefMut : ClashEmptyStringRef {}
class BorrowedClashEmptyString internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<ClashEmptyString>(_Native, ptr, len, node, epoch, lenders), ClashEmptyStringRef {}
class BorrowedClashEmptyStringMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<ClashEmptyString>(_Native, ptr, len, node, epoch, lenders), ClashEmptyStringRefMut {}
class ClashEmptyString internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClashEmptyStringRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClashStoreRef {
	@kotlin.jvm.JvmName("free") fun free(): kotlin.UInt
	@kotlin.jvm.JvmName("close_") fun close_(): kotlin.UInt
	fun wait_()
	fun finalize_()
	@kotlin.jvm.JvmName("take-kotlin") fun take(ticket: api.Ticket): kotlin.UInt
	@kotlin.jvm.JvmName("count") fun count(): kotlin.UInt
	@kotlin.jvm.JvmName("open") fun open(): kotlin.UInt
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClashStoreRefMut : ClashStoreRef {}
class BorrowedClashStore internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<ClashStore>(_Native, ptr, len, node, epoch, lenders), ClashStoreRef {}
class BorrowedClashStoreMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<ClashStore>(_Native, ptr, len, node, epoch, lenders), ClashStoreRefMut {}
class ClashStore internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClashStoreRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(count: kotlin.UInt): api.ClashStore
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("take_-kotlin") fun take(ticket: api.Ticket): kotlin.UInt
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("count_") fun count(): kotlin.UInt
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("open_") fun open(): api.ClashStore
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClashReaderRef {
	@kotlin.jvm.JvmName("wait_") fun wait_(ms: kotlin.ULong)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClashReaderRefMut : ClashReaderRef {
	@kotlin.jvm.JvmName("readByte") @kotlin.jvm.Throws(ClashMalformedException::class) fun readByte(): kotlin.UByte
	@kotlin.jvm.Throws(ClashMalformedException::class) fun unreadByte()
}
class BorrowedClashReader internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<ClashReader>(_Native, ptr, len, node, epoch, lenders), ClashReaderRef {}
class BorrowedClashReaderMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<ClashReader>(_Native, ptr, len, node, epoch, lenders), ClashReaderRefMut {}
class ClashReader internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClashReaderRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(bytes: rust2.std.Bytes): api.ClashReader
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClashNotchRef : kotlin.Comparable<ClashNotchRef> {
	fun partialCompareTo(other: ClashNotchRef): kotlin.Int?
	override fun compareTo(other: ClashNotchRef): kotlin.Int
	fun clone(): ClashNotch
	@kotlin.jvm.JvmName("count") fun count(): kotlin.UInt
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClashNotchRefMut : ClashNotchRef {}
class BorrowedClashNotch internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<ClashNotch>(_Native, ptr, len, node, epoch, lenders), ClashNotchRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
class BorrowedClashNotchMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<ClashNotch>(_Native, ptr, len, node, epoch, lenders), ClashNotchRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
class ClashNotch internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClashNotchRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.ClashNotch
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(count: kotlin.UInt): api.ClashNotch
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TlsSessionRef {
	fun alpn(): rust2.std.Str
	fun lifetime(): api.TlsPolicyLifetime
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TlsSessionRefMut : TlsSessionRef {}
class BorrowedTlsSession internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<TlsSession>(_Native, ptr, len, node, epoch, lenders), TlsSessionRef {}
class BorrowedTlsSessionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<TlsSession>(_Native, ptr, len, node, epoch, lenders), TlsSessionRefMut {}
class TlsSession internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TlsSessionRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface UrlRef : kotlin.Comparable<UrlRef> {
	fun partialCompareTo(other: UrlRef): kotlin.Int?
	override fun compareTo(other: UrlRef): kotlin.Int
	fun clone(): Url
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface UrlRefMut : UrlRef {}
class BorrowedUrl internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Url>(_Native, ptr, len, node, epoch, lenders), UrlRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
class BorrowedUrlMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Url>(_Native, ptr, len, node, epoch, lenders), UrlRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
class Url internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, UrlRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(StringException::class) fun parse(input: rust2.std.Arg<rust2.std.Str>): api.Url
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface JsonRef {
	fun toText(): rust2.std.Str
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface JsonRefMut : JsonRef {}
class BorrowedJson internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Json>(_Native, ptr, len, node, epoch, lenders), JsonRef {}
class BorrowedJsonMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Json>(_Native, ptr, len, node, epoch, lenders), JsonRefMut {}
class Json internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, JsonRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(StringException::class) fun parse(input: rust2.std.Arg<rust2.std.Str>): api.Json
	}
}
class Instant internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, kotlin.Comparable<Instant> {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): api.Instant
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: api.Instant): kotlin.Int?
	override fun compareTo(other: api.Instant): kotlin.Int
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface IoErrorRef {
	fun kind(): api.IoErrorKind
	fun rawOsError(): kotlin.Int?
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface IoErrorRefMut : IoErrorRef {}
class BorrowedIoError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<IoError>(_Native, ptr, len, node, epoch, lenders), IoErrorRef {
	override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
class BorrowedIoErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<IoError>(_Native, ptr, len, node, epoch, lenders), IoErrorRefMut {
	override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
class IoError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, IoErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	override fun debug(): kotlin.String
}
class StdNumParseIntError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
}
class TlsConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): api.TlsConfig
}
class TlsCert internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
}
class TlsResolver internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): api.TlsResolver
}
class TlsCodec internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SpawnedRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SpawnedRefMut : SpawnedRef {}
class BorrowedSpawned internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Spawned>(_Native, ptr, len, node, epoch, lenders), SpawnedRef {}
class BorrowedSpawnedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Spawned>(_Native, ptr, len, node, epoch, lenders), SpawnedRefMut {}
class Spawned internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, SpawnedRefMut {
	override fun close()
	@kotlin.jvm.JvmName("join") fun join(): kotlin.UInt
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(task: () -> kotlin.UInt): api.Spawned
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LogThreadRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LogThreadRefMut : LogThreadRef {}
class BorrowedLogThread internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<LogThread>(_Native, ptr, len, node, epoch, lenders), LogThreadRef {}
class BorrowedLogThreadMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<LogThread>(_Native, ptr, len, node, epoch, lenders), LogThreadRefMut {}
class LogThread internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, LogThreadRefMut {
	override fun close()
	fun join(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(log: api.Log, line: rust2.std.Str): api.LogThread
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LogKeeperRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface LogKeeperRefMut : LogKeeperRef {}
class BorrowedLogKeeper internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<LogKeeper>(_Native, ptr, len, node, epoch, lenders), LogKeeperRef {}
class BorrowedLogKeeperMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<LogKeeper>(_Native, ptr, len, node, epoch, lenders), LogKeeperRefMut {}
class LogKeeper internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, LogKeeperRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(log: api.Log): api.LogKeeper
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PinnedRef {
	@get:kotlin.jvm.JvmName("getValueGet") val valueGet: kotlin.ULong
	fun tally(): api.BorrowedTally
	fun part(): api.BorrowedPart
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PinnedRefMut : PinnedRef {
	@kotlin.jvm.JvmName("valueSet") fun valueSet(value: kotlin.ULong)
}
class BorrowedPinned internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Pinned>(_Native, ptr, len, node, epoch, lenders), PinnedRef {}
class BorrowedPinnedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Pinned>(_Native, ptr, len, node, epoch, lenders), PinnedRefMut {}
class Pinned internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, PinnedRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: kotlin.ULong): api.Pinned
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GuardedRef {
	@get:kotlin.jvm.JvmName("getNGet") val nGet: kotlin.ULong
	val onGet: kotlin.Boolean
	@kotlin.jvm.JvmName("count") fun count(): kotlin.ULong
	@kotlin.jvm.JvmName("steps") fun steps(): kotlin.ULong
	@kotlin.jvm.JvmName("locals") fun locals(): kotlin.UInt
	@kotlin.jvm.JvmName("visit") fun visit(): kotlin.UInt
	fun again(): api.Plain
	fun againIfOn(): api.Plain?
	fun fields(): api.PlainFields
	fun state(): api.PlainState
	@kotlin.jvm.JvmName("beside") fun beside(text: rust2.std.Arg<rust2.std.Str>): kotlin.ULongArray
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GuardedRefMut : GuardedRef {}
class BorrowedGuarded internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Guarded>(_Native, ptr, len, node, epoch, lenders), GuardedRef {}
class BorrowedGuardedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Guarded>(_Native, ptr, len, node, epoch, lenders), GuardedRefMut {}
class Guarded internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, GuardedRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(n: kotlin.ULong): api.Guarded
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BarrierRef {
	fun open()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BarrierRefMut : BarrierRef {}
class BorrowedBarrier internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Barrier>(_Native, ptr, len, node, epoch, lenders), BarrierRef {}
class BorrowedBarrierMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Barrier>(_Native, ptr, len, node, epoch, lenders), BarrierRefMut {}
class Barrier internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BarrierRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): api.Barrier
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): api.Barrier
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HookedRef {
	@get:kotlin.jvm.JvmName("getNGet") val nGet: kotlin.ULong
	@kotlin.jvm.JvmName("count") fun count(): kotlin.ULong
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HookedRefMut : HookedRef {
	@kotlin.jvm.JvmName("nSet") fun nSet(value: kotlin.ULong)
}
class BorrowedHooked internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Hooked>(_Native, ptr, len, node, epoch, lenders), HookedRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedHookedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Hooked>(_Native, ptr, len, node, epoch, lenders), HookedRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class Hooked internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HookedRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(n: kotlin.ULong): api.Hooked
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ForgedRef {
	@get:kotlin.jvm.JvmName("getNGet") val nGet: kotlin.ULong
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ForgedRefMut : ForgedRef {
	@kotlin.jvm.JvmName("nSet") fun nSet(value: kotlin.ULong)
}
class BorrowedForged internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Forged>(_Native, ptr, len, node, epoch, lenders), ForgedRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedForgedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Forged>(_Native, ptr, len, node, epoch, lenders), ForgedRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class Forged internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ForgedRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(n: kotlin.ULong): api.Forged
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PartRef {
	@get:kotlin.jvm.JvmName("getValueGet") val valueGet: kotlin.ULong
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PartRefMut : PartRef {
	@kotlin.jvm.JvmName("valueSet") fun valueSet(value: kotlin.ULong)
}
class BorrowedPart internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Part>(_Native, ptr, len, node, epoch, lenders), PartRef {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class BorrowedPartMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Part>(_Native, ptr, len, node, epoch, lenders), PartRefMut {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	override fun debug(): kotlin.String
}
class Part internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, PartRefMut {
	override fun close()
	override fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
sealed interface RustSetRung
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TolledRef {
	fun clone(): Tolled
	@kotlin.jvm.JvmName("n") fun n(): kotlin.ULong
	fun alone(): kotlin.collections.List<api.Tolled>
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TolledRefMut : TolledRef {}
class BorrowedTolled internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : Ref<Tolled>(_Native, ptr, len, node, epoch, lenders), TolledRef {
	override fun debug(): kotlin.String
}
class BorrowedTolledMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Tolled>(_Native, ptr, len, node, epoch, lenders), TolledRefMut {
	override fun debug(): kotlin.String
}
class Tolled internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TolledRefMut {
	override fun close()
	override fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(n: kotlin.ULong): api.Tolled
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("rungs") fun rungs(rungs: Ref<api.RustSetRung>): kotlin.ULong
	}
}
interface Log {
	fun log(level: kotlin.UByte, line: rust2.std.Str): kotlin.Boolean
	interface Java {
		fun log(level: kotlin.Byte, line: rust2.std.Str): kotlin.Boolean
	}
	companion object {
		@kotlin.jvm.JvmStatic fun of(java: Java): Log
	}
}
interface Sensor {
	fun read(): kotlin.UInt
	fun `interface`(): kotlin.UByte
	fun close()
	interface Java {
		fun read(): kotlin.Int
		fun interface_(): kotlin.Byte
		fun close()
	}
	companion object {
		@kotlin.jvm.JvmStatic fun of(java: Java): Sensor
	}
}
interface Scan {
	fun scan(payload: rust2.std.Bytes, rest: rust2.std.Bytes?): kotlin.ULong
	interface Java {
		fun scan(payload: rust2.std.Bytes, rest: rust2.std.Bytes?): kotlin.Long
	}
	companion object {
		@kotlin.jvm.JvmStatic fun of(java: Java): Scan
	}
}
interface Beat {
	fun beat(): kotlin.UInt
	interface Java {
		fun beat(): kotlin.Int
	}
	companion object {
		@kotlin.jvm.JvmStatic fun of(java: Java): Beat
	}
}
interface Turner {
	fun by(): kotlin.ULong
	@kotlin.Deprecated("turn `Turner::by` instead") fun once(): kotlin.ULong
	interface Java {
		fun by(): kotlin.Long
		@kotlin.Deprecated("turn `Turner::by` instead") fun once(): kotlin.Long
	}
	companion object {
		@kotlin.jvm.JvmStatic fun of(java: Java): Turner
	}
}
interface Undo {
	fun delete(n: kotlin.UInt): kotlin.UInt
	fun free(): kotlin.UInt
	fun type(): kotlin.UByte
	interface Java {
		fun delete(n: kotlin.Int): kotlin.Int
		fun free(): kotlin.Int
		fun type(): kotlin.Byte
	}
	companion object {
		@kotlin.jvm.JvmStatic fun of(java: Java): Undo
	}
}
interface Stretch {
	fun stretch(): rust2.std.USize
	interface Java {
		fun stretch(): kotlin.Long
	}
	companion object {
		@kotlin.jvm.JvmStatic fun of(java: Java): Stretch
	}
}
interface ClashSource {
	fun wait_()
	fun readByte(): kotlin.UByte
	interface Java {
		fun wait_()
		fun readByte(): kotlin.Byte
	}
	companion object {
		@kotlin.jvm.JvmStatic fun of(java: Java): ClashSource
	}
}
interface ClashEraser {
	fun delete_(new2: kotlin.UByte, new: kotlin.UByte): kotlin.UByte
	fun delete(): kotlin.UByte
	interface Java {
		fun delete_(new2: kotlin.Byte, new: kotlin.Byte): kotlin.Byte
		fun delete(): kotlin.Byte
	}
	companion object {
		@kotlin.jvm.JvmStatic fun of(java: Java): ClashEraser
	}
}
interface ClashCount {
	fun next(): kotlin.UInt
	interface Java {
		fun next(): kotlin.Int
	}
	companion object {
		@kotlin.jvm.JvmStatic fun of(java: Java): ClashCount
	}
}
sealed interface RustOptionReading
data class Tuple1<T1>(val first: T1) : rust2.std.Keyable {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@rust2.std.RuntimeApi override fun __keyClone(): kotlin.Any
	@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
}
data class Tuple4<T1, T2, T3, T4>(val first: T1, val second: T2, val third: T3, val fourth: T4) : rust2.std.Keyable {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@rust2.std.RuntimeApi override fun __keyClone(): kotlin.Any
	@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
}
sealed interface RustTupleVecU8
sealed interface RustTupleVecU8U32
sealed interface RustSliceBytes {
	companion object {
		@kotlin.jvm.JvmStatic fun of(value: kotlin.collections.List<rust2.std.Bytes>): rust2.std.Arg<RustSliceBytes>
	}
}
class BorrowedBookException(val error: api.BorrowedBook) : Exception("a borrowed `api::Book`")
sealed interface RustHashSetPathEntry
sealed interface RustVecPoint
sealed interface RustVecU8
sealed interface RustBytes
class BorrowedStringException(val error: Ref<api.RustString>) : Exception("a borrowed `String`")
class BoundsU64Exception(val error: api.BoundsU64) : Exception() {
	override val message: String
}
class ClashMalformedException(val error: api.ClashMalformed) : Exception() {
	override val message: String
}
class ErrorException(val error: api.Error) : Exception() {
	override val message: String
}
class FaultException(val error: api.Fault) : Exception() {
	override val message: String
}
class IoErrorException(val error: api.IoError) : Exception() {
	override val message: String
}
class RefusalException(val error: api.Refusal) : Exception() {
	override val message: String
}
class StampException(@get:kotlin.jvm.JvmName("getError-kotlin") val error: api.Stamp) : Exception() {
	override val message: String
	companion object {}
}
class StringException(val error: rust2.std.Str) : Exception() {
	override val message: String
}
class UIntException(@get:kotlin.jvm.JvmName("getError") val error: kotlin.UInt) : Exception() {
	override val message: String
	companion object {}
}
class kotlincollectionsListClashToneException(val error: kotlin.collections.List<api.ClashTone>) : Exception() {
	override val message: String
}
const val LIMIT: ULong
const val FAR: Long
val WASM_PAGE: UInt
const val EOF: Int
const val URL: ULong
@kotlin.Deprecated("pass a step to `Dial::turn`, whose `}` or `{` alone stays in the note") const val STEP: ULong
val WORD: rust2.std.USize @kotlin.jvm.JvmName("getWORD-kotlin")
fun hasText(note: api.Note): kotlin.Boolean
fun marked(apiMarked: api.Mark): kotlin.ULong
@kotlin.jvm.JvmName("reading") fun reading(n: kotlin.UInt): api.Reading?
@kotlin.jvm.JvmName("readingDebug") fun readingDebug(n: kotlin.UInt): rust2.std.Str
fun readingEcho(reading: api.Reading?): api.Reading?
fun readingBump(reading: RefMut<api.RustOptionReading>)
suspend fun afterCounter(counter: api.CounterRef, first: suspend () -> kotlin.Unit): kotlin.ULong
fun advance(stage: api.Stage): api.Stage
fun namesSorted(named: kotlin.Pair<api.Counter, kotlin.collections.Map<kotlin.UInt, rust2.std.Str>>): kotlin.Pair<api.Counter, kotlin.collections.List<kotlin.Pair<kotlin.UInt, rust2.std.Str>>>
fun namesListed(named: kotlin.Pair<api.Counter, kotlin.collections.List<kotlin.Pair<kotlin.UInt, rust2.std.Str>>>?): kotlin.Pair<api.Counter, kotlin.collections.List<kotlin.Pair<kotlin.UInt, rust2.std.Str>>>?
fun regroup(outer: kotlin.Pair<api.Counter, kotlin.Pair<api.Counter, kotlin.UInt>>): kotlin.Triple<kotlin.UInt, kotlin.Pair<kotlin.UInt, api.Counter>, api.Counter>
@kotlin.jvm.Throws(StringException::class) fun sameObject(a: kotlin.Any?, b: kotlin.Any?): kotlin.Boolean
@kotlin.jvm.Throws(StringException::class) fun thrown(fail: kotlin.Boolean): kotlin.ULong
@kotlin.jvm.Throws(StringException::class) fun thrownLogger(sink: api.Log): api.Logger
fun only(counter: api.Counter): api.Tuple1<api.Counter>
@kotlin.jvm.JvmName("widths") fun widths(n: kotlin.ULong): api.Tuple4<kotlin.UByte, kotlin.Short, kotlin.UInt, kotlin.ULong>
@kotlin.jvm.JvmName("divide") @kotlin.jvm.Throws(ErrorException::class) fun divide(a: kotlin.ULong, b: kotlin.ULong): kotlin.Pair<kotlin.ULong, kotlin.ULong>
@kotlin.jvm.Throws(ErrorException::class) fun corner(unit: kotlin.Boolean): kotlin.Pair<kotlin.UInt, kotlin.UInt>
suspend fun cornerLater(): kotlin.Pair<kotlin.UInt, kotlin.UInt>
@kotlin.jvm.JvmName("spread") fun spread(n: kotlin.ULong): api.Tuple4<kotlin.UByte, kotlin.Short, kotlin.UInt, kotlin.ULong>?
fun find(haystack: rust2.std.Arg<rust2.std.Bytes>, needle: rust2.std.Arg<rust2.std.Bytes>): kotlin.Pair<rust2.std.USize, rust2.std.USize>?
fun rows(points: rust2.std.Arg<kotlin.collections.List<api.Point>>): kotlin.collections.List<kotlin.Triple<rust2.std.Str, api.Shape, api.Point>>
@kotlin.jvm.Throws(StringException::class) fun port(text: rust2.std.Arg<rust2.std.Str>): kotlin.UShort
@kotlin.jvm.JvmName("span") fun span(start: kotlin.UInt, end: kotlin.UInt): kotlin.UInt
fun halves(span: rust2.std.Arg<api.Span>): kotlin.Pair<kotlin.Pair<kotlin.UInt, kotlin.UInt>, kotlin.Pair<kotlin.UInt, kotlin.UInt>>
fun doubled(value: api.Tuple1<kotlin.UInt?>?): api.Tuple1<kotlin.UInt?>?
fun title(formal: kotlin.Boolean): api.Tuple1<rust2.std.Str>?
fun named(name: rust2.std.Arg<rust2.std.Str>): api.Tuple1<rust2.std.Str>?
fun lentBack(value: Ref<api.RustTupleVecU8>): Ref<api.RustTupleVecU8>
fun boxedTuple(bytes: rust2.std.Bytes): api.Tuple1<rust2.std.Bytes>
fun swapped(pair: kotlin.Pair<rust2.std.Str, kotlin.UInt>): kotlin.Pair<kotlin.UInt, rust2.std.Str>
fun lasting(draft: api.Draft): kotlin.Boolean
fun stored(receipt: api.Receipt): kotlin.UInt
fun tallied(receipt: api.Receipt): kotlin.UInt
fun summedUpReceipt(totaled: api.Receipt): kotlin.UInt
fun erased(receipt: api.Receipt): kotlin.UInt
fun longer(a: api.Name, b: api.NameRef): api.Name
fun unnamed(): api.Name
fun total(range: api.RangeU64): kotlin.ULong
@kotlin.jvm.JvmName("reach") fun reach(start: kotlin.UInt, end: kotlin.UInt): kotlin.UInt
@kotlin.jvm.JvmName("scaled") fun scaled(v: rust2.std.U128, by: kotlin.ULong): rust2.std.U128?
fun pair(): api.Batch2
fun drain4(batch: api.BatchRefMut): kotlin.ULong
fun drain2(batch: api.Batch2RefMut): kotlin.ULong
@kotlin.jvm.JvmName("capacities44-kotlin") fun capacities44(a: api.BatchRef, b: api.BatchRef): rust2.std.USize
@kotlin.jvm.JvmName("capacities42-kotlin") fun capacities42(a: api.BatchRef, b: api.Batch2Ref): rust2.std.USize
@kotlin.jvm.JvmName("capacities24-kotlin") fun capacities24(a: api.Batch2Ref, b: api.BatchRef): rust2.std.USize
@kotlin.jvm.JvmName("capacities22-kotlin") fun capacities22(a: api.Batch2Ref, b: api.Batch2Ref): rust2.std.USize
@kotlin.jvm.JvmName("fill4") suspend fun fill4(batch: api.BatchRefMut, v: kotlin.UInt): kotlin.UIntArray
@kotlin.jvm.JvmName("fill2") suspend fun fill2(batch: api.Batch2RefMut, v: kotlin.UInt): kotlin.UIntArray
@kotlin.jvm.JvmName("widen") fun widen(range: api.RangeU64, by: kotlin.ULong): api.RangeU64
@kotlin.jvm.JvmName("indices-kotlin") fun indices(len: rust2.std.USize): api.RangeUsize
@kotlin.jvm.JvmName("beyond-kotlin") fun beyond(n: rust2.std.ISize): api.BoundIsize
@kotlin.jvm.JvmName("count-kotlin") fun count(range: api.BoundsU64): rust2.std.USize
@kotlin.jvm.JvmName("end") fun end(limit: kotlin.ULong): api.BoundU64
@kotlin.jvm.JvmName("ends") fun ends(limit: kotlin.ULong): kotlin.Pair<api.BoundU64, api.BoundU64>
@kotlin.jvm.JvmName("below") @kotlin.jvm.Throws(BoundsU64Exception::class) fun below(n: kotlin.ULong, limit: kotlin.ULong): kotlin.ULong
suspend fun drive(start: api.Moment, poll: (api.Moment, api.Waiter) -> api.Moment?): rust2.std.Str
@kotlin.jvm.JvmName("made") fun made(n: kotlin.UInt, make: (kotlin.UInt) -> rust2.std.Str): rust2.std.Str
fun tickets(entries: kotlin.collections.List<kotlin.Pair<rust2.std.Str, api.Ticket>>): kotlin.collections.List<kotlin.Pair<rust2.std.Str, api.Ticket>>
@kotlin.jvm.JvmName("reissue-kotlin") fun reissue(ticket: api.Ticket, swap: (api.Ticket) -> api.Ticket): api.Ticket
@kotlin.jvm.JvmName("reissueLent-kotlin") fun reissueLent(ticket: api.Ticket, swap: (api.Ticket) -> api.Ticket): api.Ticket
@kotlin.jvm.JvmName("seat") fun seat(mark: api.Mark, row: kotlin.UInt): api.Seat
fun frontSeat(seats: Ref<kotlin.collections.List<api.Seat>>): Ref<api.Seat>?
fun admit(entry: api.Tuple4<api.Counter, api.Mark, api.Seat, api.Choice>): kotlin.ULong
fun choose(choice: api.Choice): kotlin.ULong
fun heft(marked: kotlin.Pair<api.Mark, rust2.std.Bytes>, lent: Ref<api.Parcel>, moved: kotlin.Pair<api.Counter, rust2.std.Bytes>): kotlin.ULong
@kotlin.jvm.Throws(StringException::class) fun spend(e: api.Counter, it: api.Counter): kotlin.ULong
fun isKept(status: api.Status): kotlin.Boolean
@kotlin.jvm.Throws(StringException::class) fun attempt(check: () -> kotlin.Unit)
@kotlin.jvm.JvmName("tail") @kotlin.jvm.Throws(IoErrorException::class) fun tail(file: java.nio.channels.SeekableByteChannel, len: kotlin.ULong): kotlin.Pair<rust2.std.Bytes, kotlin.ULong>
@kotlin.jvm.JvmName("seekTo") @kotlin.jvm.Throws(IoErrorException::class) fun seekTo(file: java.nio.channels.SeekableByteChannel, at: kotlin.ULong): kotlin.ULong
@kotlin.jvm.JvmName("halved") suspend fun halved(n: kotlin.UInt): kotlin.UInt?
@kotlin.jvm.JvmName("yielded") suspend fun yielded(value: kotlin.UInt): kotlin.UInt
@kotlin.jvm.JvmName("after") suspend fun after(first: suspend () -> kotlin.Unit, value: kotlin.UInt): kotlin.UInt
suspend fun <T> awaited(future: suspend () -> T): T
suspend fun <T> awaitedSend(future: suspend () -> T): T
suspend fun widened(future: suspend () -> kotlin.UInt): kotlin.ULong
suspend fun quoted(future: suspend () -> rust2.std.Str): rust2.std.Str
suspend fun located(future: suspend () -> api.Label): rust2.std.Str
suspend fun adopted(future: suspend () -> api.Counter): rust2.std.Str
suspend fun placed(future: suspend () -> api.Point): rust2.std.Str
@kotlin.jvm.Throws(ErrorException::class) suspend fun verified(future: suspend () -> kotlin.Unit): kotlin.UInt
suspend fun framed(future: suspend () -> rust2.std.Bytes): rust2.std.Str
suspend fun chunked(future: suspend () -> rust2.std.Bytes): rust2.std.Str
suspend fun spanned(future: suspend () -> api.RangeU32): rust2.std.Str
suspend fun gauged(future: suspend () -> api.NeedleF32): rust2.std.Str
suspend fun <T> started(future: suspend () -> T): T
fun starts(): kotlin.UInt
suspend fun <T> labeled(label: Ref<Str>, future: suspend () -> T): T
suspend fun <T> both(first: suspend () -> kotlin.Any?, second: suspend () -> T): T
suspend fun consume(future: suspend () -> kotlin.Unit): kotlin.UInt
@kotlin.jvm.JvmName("within") @kotlin.jvm.Throws(ErrorException::class) suspend fun <T> within(polls: kotlin.UInt, future: suspend () -> T): T
@kotlin.jvm.JvmName("withinAt-kotlin") @kotlin.jvm.Throws(ErrorException::class) suspend fun <T> withinAt(now: api.Stamp, deadline: api.Stamp, future: suspend () -> T): T
@kotlin.jvm.JvmName("past-kotlin") @kotlin.jvm.Throws(StampException::class) fun past(at: api.Stamp, deadline: api.Stamp): api.Stamp
@kotlin.jvm.JvmName("odd") @kotlin.jvm.Throws(UIntException::class) fun odd(n: kotlin.UInt): kotlin.UInt
@kotlin.jvm.JvmName("momentAt") @kotlin.jvm.Throws(StringException::class) fun momentAt(ticks: kotlin.ULong, rate: kotlin.ULong): api.Moment
@kotlin.jvm.JvmName("stampAt-kotlin") @kotlin.jvm.Throws(StringException::class) fun stampAt(millis: kotlin.ULong): api.Stamp
fun shifted(moment: api.Moment, shift: (api.Moment) -> api.Moment): api.Moment
fun jvmSum(field: api.JvmField, method: api.JvmStatic, opt: api.OptIn): kotlin.UInt
@kotlin.jvm.JvmName("clockedAfter") fun clockedAfter(clocked: api.Clocked, ticks: kotlin.ULong): api.Clocked
fun emit(log: api.Log, lines: rust2.std.Bytes): kotlin.UInt
fun sensed(sensor: api.Sensor): kotlin.UInt
@kotlin.jvm.JvmName("counted") @kotlin.jvm.Throws(ErrorException::class) suspend fun counted(n: kotlin.UInt, count: (kotlin.UInt) -> kotlin.Unit): kotlin.UInt
fun filter(lines: rust2.std.Bytes, keep: (kotlin.UByte, rust2.std.Str) -> kotlin.Boolean): kotlin.UInt
suspend fun logLater(log: api.Log): kotlin.Boolean
@kotlin.jvm.JvmName("logCounts") fun logCounts(log: api.Log, level: kotlin.UByte, counter: api.CounterRef, more: kotlin.collections.List<api.Counter>): kotlin.UInt
fun onFirstThread(): kotlin.Boolean
fun localsDropped(): kotlin.UInt
fun badgesOnOwnThread(badges: kotlin.collections.List<api.Badged>): kotlin.Boolean
fun badgesHeld(badges: kotlin.collections.List<api.Badged>?): kotlin.UInt?
fun badgedFill(slot: rust2.std.Mut<api.Badged?>): kotlin.Boolean
fun localByBadges(badges: kotlin.collections.List<api.Badged>): api.Local
fun localByBadging(badging: api.Badging): api.Local
fun localByMaybe(maybe: api.MaybeBadged): api.Local
fun localByPair(pair: kotlin.Pair<kotlin.UInt, api.Badge?>): api.Local
fun fudgedSlice(): Ref<kotlin.collections.List<api.Fudged>>
fun localOrNew(local: api.Local?): api.Local
suspend fun localOrNewLater(local: api.Local?): api.Local
fun bumpEither(first: api.Local?, second: api.LocalRef): kotlin.UInt
fun withLocal(f: (api.Local) -> kotlin.UInt): kotlin.UInt
@kotlin.jvm.JvmName("withMark") fun withMark(mark: kotlin.UInt, f: () -> kotlin.UInt): kotlin.UInt
fun threadMark(): kotlin.UInt
suspend fun withLocalLater(f: (api.Local) -> kotlin.UInt): kotlin.UInt
suspend fun localAfter(): api.Local
@kotlin.jvm.JvmName("localLater") suspend fun localLater(n: kotlin.UInt): kotlin.UInt
@kotlin.jvm.JvmName("foundLater") @kotlin.jvm.Throws(IoErrorException::class) suspend fun foundLater(n: kotlin.UInt): kotlin.UInt
@kotlin.jvm.JvmName("pollTripled") suspend fun pollTripled(n: kotlin.UInt): kotlin.UInt
fun watch(gauge: api.GaugeRef, watch: (api.Gauge) -> kotlin.ULong): kotlin.ULong
@kotlin.jvm.JvmName("tokenBytes") fun tokenBytes(id: kotlin.UInt, len: kotlin.UInt): rust2.std.Bytes
@kotlin.jvm.JvmName("tokenSlice") fun tokenSlice(id: kotlin.UInt, len: kotlin.UInt, of: kotlin.UInt): rust2.std.Bytes
fun byteFields(full: kotlin.Boolean): api.ByteFields
@kotlin.jvm.JvmName("checkFields-kotlin") fun checkFields(value: api.ByteFields, borrowed: rust2.std.Arg<api.ByteFields>, batch: kotlin.collections.List<api.ByteFields>, slice: rust2.std.Arg<kotlin.collections.List<api.ByteFields>>): rust2.std.USize
@kotlin.jvm.JvmName("readField-kotlin") fun readField(read: (rust2.std.Bytes, rust2.std.Option<rust2.std.Bytes>?) -> rust2.std.USize): rust2.std.USize
@kotlin.jvm.JvmName("callPacket-kotlin") fun callPacket(make: () -> api.Packet): rust2.std.USize
fun callParcel(make: () -> api.Parcel): kotlin.ULong
@kotlin.jvm.JvmName("callBatch-kotlin") fun callBatch(make: (kotlin.UInt) -> api.PacketBatch?): rust2.std.USize
@kotlin.jvm.JvmName("returnPacket-kotlin") suspend fun returnPacket(make: suspend () -> api.Packet): rust2.std.USize
fun nextPacket(packet: api.Packet): api.Packet
@kotlin.jvm.Throws(StringException::class) fun fingerprint(hex: rust2.std.Arg<rust2.std.Str>): ArrayU8x4
fun dropped(): kotlin.UInt
fun bumpBoth(a: api.TallyRef, b: api.TallyRef): kotlin.UInt
@kotlin.jvm.JvmName("offset") fun offset(by: () -> kotlin.UInt, byData: kotlin.UInt): kotlin.UInt
@kotlin.jvm.JvmName("shift") fun shift(by: () -> kotlin.UInt, cBy: kotlin.UInt): kotlin.UInt
@kotlin.jvm.JvmName("walk") fun walk(steps: kotlin.ULong, visit: (api.Cursor) -> kotlin.ULong): kotlin.ULong
@kotlin.jvm.JvmName("each") fun each(steps: kotlin.UInt, visit: (kotlin.UInt) -> kotlin.Unit): kotlin.UInt
fun peek(tally: api.TallyRef, peek: (api.Tally) -> kotlin.UInt): kotlin.UInt
@kotlin.jvm.JvmName("len-kotlin") fun len(payload: rust2.std.Arg<rust2.std.Bytes>): rust2.std.USize
fun hex(payload: rust2.std.Bytes): rust2.std.Str
fun timedHex(payload: rust2.std.Bytes): rust2.std.Str
fun sampleHex(sample: rust2.std.Arg<rust2.std.Bytes>): rust2.std.Str
fun queuedHex(queued: rust2.std.Bytes): rust2.std.Str
fun tickName(tick: api.Label): rust2.std.Str
fun rootedName(rooted: api.Label): rust2.std.Str
fun storedText(stored: rust2.std.Arg<rust2.std.Str>): rust2.std.Str
fun layerName(layer: api.Label): rust2.std.Str
fun greet(name: rust2.std.Str, shape: api.Shape): rust2.std.Str
fun describe(event: Ref<api.Event>): rust2.std.Str
@kotlin.jvm.JvmName("tag") fun tag(size: api.Size, tag: kotlin.UByte): api.PairSizeU8
fun cross(left: api.LeftRightU8, right: api.RightLeftU8): kotlin.UByte
fun keptPoint(from: api.Point): kotlin.ULong
fun keptCounter(from: api.Counter): kotlin.ULong
fun keptSize(from: api.Size): kotlin.ULong
fun keptWrapU32(from: api.WrapU32): kotlin.ULong
fun keptPolarPoint(from: api.PolarPoint): kotlin.ULong
fun keepPoint(kept: api.Point): kotlin.Int
fun keptOrPoint(kept: api.Point?): kotlin.Int
fun keeperPoint(keeper: api.Point): kotlin.Int
val BOXED: api.BoxedU16
fun keeps(log: api.Log): api.BoxedU8
fun weighPoint(from: api.Point): kotlin.UInt
fun applyNonZeroU16(pair: api.PairNonZeroU16, f: (rust2.std.NonZeroU16) -> kotlin.UInt): kotlin.UInt
fun applyU32(pair: api.PairU32, f: (kotlin.UInt) -> kotlin.UInt): kotlin.UInt
fun reportNonZeroU16(pair: api.PairNonZeroU16, log: api.Log): kotlin.UInt
fun reportU32(pair: api.PairU32, log: api.Log): kotlin.UInt
fun tallyLogCount(log: api.Log): kotlin.UInt
fun wind(whole: api.PolarTurn, part: api.Polar_Turn): kotlin.UInt
fun area(size: api.Size): kotlin.ULong
fun seedsPointPoint(from: api.Point): kotlin.ULong
fun seedsPointCounter(from: api.CounterRef): kotlin.ULong
fun seedsPointSize(from: api.Size): kotlin.ULong
fun seedsPointWrapU32(from: api.WrapU32): kotlin.ULong
fun seedsPointPolarPoint(from: api.PolarPoint): kotlin.ULong
fun seedsCounterPoint(from: api.Point): kotlin.ULong
fun seedsCounterCounter(from: api.CounterRef): kotlin.ULong
fun seedsCounterSize(from: api.Size): kotlin.ULong
fun seedsCounterWrapU32(from: api.WrapU32): kotlin.ULong
fun seedsCounterPolarPoint(from: api.PolarPoint): kotlin.ULong
@kotlin.jvm.JvmName("grow") fun grow(area: api.AreaRef, by: kotlin.UInt): api.Area
@kotlin.jvm.JvmName("wide") fun wide(value: kotlin.UInt): api.SlotU32
fun host(url: api.UrlRef): rust2.std.Str?
@kotlin.jvm.Throws(StringException::class) fun resolve(base: api.Url, path: rust2.std.Arg<rust2.std.Str>): api.Url
fun ports(addrs: kotlin.collections.List<rust2.std.SocketAddr>): kotlin.UShortArray
fun doubledTtl(ttl: rust2.std.Duration): rust2.std.Duration
fun file(dir: rust2.std.PathBuf, name: rust2.std.Arg<rust2.std.Str>): rust2.std.PathBuf
fun stray(): rust2.std.PathBuf
fun visitStray(visit: (rust2.std.PathBuf) -> kotlin.Unit)
@kotlin.jvm.JvmName("nextChar-kotlin") fun nextChar(c: rust2.std.Scalar): rust2.std.Scalar?
fun extended(duration: rust2.std.Duration, by: rust2.std.Duration): rust2.std.Duration?
fun parents(paths: kotlin.collections.List<rust2.std.PathBuf>): kotlin.collections.List<rust2.std.PathBuf?>
fun words(text: rust2.std.Arg<rust2.std.Str>): kotlin.collections.List<rust2.std.Str>
fun sentence(words: kotlin.collections.List<rust2.std.Str>?): rust2.std.Str
@kotlin.jvm.JvmName("putNumber") fun putNumber(value: kotlin.UInt, buf: rust2.std.Mut<rust2.std.Bytes>)
fun secondLater(w235: rust2.std.Duration): rust2.std.Duration
@kotlin.jvm.Throws(ErrorException::class) fun digit(r: rust2.std.Mut<rust2.std.Bytes>): kotlin.UByte
@kotlin.jvm.JvmName("pushCounted") fun pushCounted(entry: RefMut<api.RustTupleVecU8U32>, byte: kotlin.UByte): kotlin.UInt
fun nudge(point: RefMut<api.Point>, by: kotlin.Int)
fun nudgeBy(point: RefMut<api.Point>, refusal: api.RefusalRef)
fun secure(alpn: rust2.std.Arg<rust2.std.Str>): api.TlsConfig
fun alpn(config: api.TlsConfig): rust2.std.Str
fun alpnLent(config: api.TlsConfig): rust2.std.Str
fun certify(der: rust2.std.Arg<rust2.std.Bytes>): api.TlsCert
@kotlin.jvm.JvmName("byteLen-kotlin") suspend fun byteLen(bytes: Ref<Bytes>): rust2.std.USize
@kotlin.jvm.JvmName("certLen-kotlin") fun certLen(cert: api.TlsCert): rust2.std.USize
fun certDer(cert: api.TlsCert): rust2.std.Bytes
@kotlin.jvm.JvmName("chainLen-kotlin") fun chainLen(chain: kotlin.collections.List<api.TlsCert>): rust2.std.USize
@kotlin.jvm.Throws(StringException::class) fun verify(cert: api.TlsCert): kotlin.UInt
@kotlin.jvm.Throws(StringException::class) fun parseCert(text: Ref<Str>): kotlin.UInt
@kotlin.jvm.Throws(StringException::class) suspend fun parseLater(text: Ref<Str>): kotlin.UInt
fun resolver(name: rust2.std.Arg<rust2.std.Str>): api.TlsResolver
fun resolved(resolver: api.TlsResolver): rust2.std.Str
fun failure(message: rust2.std.Arg<rust2.std.Str>): api.IoError
fun failureMessage(error: api.IoErrorRef): rust2.std.Str
fun failureKind(error: api.IoError): rust2.std.Str
fun failureCode(error: api.IoError): kotlin.Int?
@kotlin.jvm.Throws(IoErrorException::class) fun attemptIo(code: kotlin.Int, message: rust2.std.Arg<rust2.std.Str>, invalid: kotlin.Boolean): kotlin.UInt
@kotlin.jvm.Throws(IoErrorException::class) fun attemptFuturesIo(code: kotlin.Int): kotlin.UInt
fun unparsed(text: rust2.std.Arg<rust2.std.Str>): api.StdNumParseIntError
fun unparsedMessage(error: api.StdNumParseIntError): rust2.std.Str
fun unparsedKind(error: api.StdNumParseIntError): rust2.std.Str
fun sumAll(items: kotlin.collections.List<kotlin.UInt>): kotlin.UInt
fun heavierCounter(a: api.CounterRef, b: api.CounterRef): api.BorrowedCounter
fun weighAllCounter(items: kotlin.collections.List<api.Counter>): kotlin.ULong
@kotlin.jvm.JvmName("offeredLen-kotlin") fun offeredLen(alpns: kotlin.collections.List<rust2.std.Bytes>): rust2.std.USize
fun joinWords(words: kotlin.collections.List<rust2.std.Str>): rust2.std.Str
@kotlin.jvm.JvmName("resume") @kotlin.jvm.Throws(StringException::class) fun resume(alpn: rust2.std.Arg<rust2.std.Str>, seconds: kotlin.UInt): api.TlsSession
@kotlin.jvm.JvmName("either-kotlin") fun either(text: rust2.std.Str?): rust2.std.USize
@kotlin.jvm.JvmName("eitherLater-kotlin") suspend fun eitherLater(text: rust2.std.Str?): rust2.std.USize
fun prefixed(payload: rust2.std.Arg<rust2.std.Bytes>, prefix: rust2.std.Bytes?): rust2.std.Bytes
fun sumLists(a: kotlin.IntArray, b: kotlin.IntArray?, c: kotlin.IntArray?): kotlin.Int
fun coordinates(point: api.Point?): kotlin.Int
@kotlin.jvm.JvmName("chunks-kotlin") fun chunks(bytes: rust2.std.Arg<rust2.std.Bytes>, size: rust2.std.USize): kotlin.collections.List<rust2.std.Bytes>
fun counters(names: kotlin.collections.List<rust2.std.Str>): kotlin.collections.List<api.Counter>
fun worth(some: kotlin.collections.List<api.Counter>?, boxed: kotlin.collections.List<api.Counter>): kotlin.ULong
fun heldCount(held: api.Tuple1<api.Counter>?): kotlin.ULong?
fun boxedCounter(name: rust2.std.Str?): api.Counter?
fun boxedName(boxed: api.Counter?): rust2.std.Str?
@kotlin.jvm.JvmName("less") fun less(value: kotlin.UInt, value2: kotlin.UInt): kotlin.UInt
fun sums(rows: kotlin.collections.List<kotlin.UIntArray>): kotlin.UIntArray
fun least(sets: kotlin.collections.List<kotlin.collections.List<kotlin.UInt>>): kotlin.collections.List<kotlin.collections.List<kotlin.UInt>>
fun splitLast(items: kotlin.IntArray): api.Tuple2<kotlin.IntArray, kotlin.UInt>
fun sumU32(items: rust2.std.Arg<kotlin.UIntArray>): kotlin.ULong
fun doubledI64(items: rust2.std.Arg<kotlin.LongArray>): kotlin.LongArray
@kotlin.jvm.JvmName("visitChunks-kotlin") fun visitChunks(payload: rust2.std.Arg<rust2.std.Bytes>, size: rust2.std.USize, visit: (rust2.std.Bytes?) -> kotlin.ULong): kotlin.ULongArray
fun scanned(scan: api.Scan, payload: rust2.std.Bytes): kotlin.ULong
fun boxedFloats(items: kotlin.DoubleArray): kotlin.DoubleArray
fun summed(points: kotlin.collections.List<api.Point>): api.Point
fun breadth(limits: api.LimitsDuration): rust2.std.Duration
fun byteLimits(low: rust2.std.Bytes, high: rust2.std.Bytes): api.LimitsBytes
fun joined(parts: rust2.std.Arg<api.RustSliceBytes>): rust2.std.Bytes
fun firstOf(items: Ref<kotlin.collections.List<rust2.std.Str>>): Ref<api.RustString>?
fun readLen(reader: rust2.std.Arg<rust2.std.Bytes>): kotlin.ULong
@kotlin.jvm.JvmName("longest-kotlin") fun longest(words: kotlin.collections.List<rust2.std.Str>): rust2.std.USize
fun encode(value: api.JsonRef): rust2.std.Str
fun tagged(doc: api.Json, tag: rust2.std.Arg<rust2.std.Str>): api.Json
fun entries(entries: kotlin.collections.List<kotlin.Pair<rust2.std.Str, api.Json>>, tag: rust2.std.Arg<rust2.std.Str>): kotlin.collections.List<kotlin.Pair<rust2.std.Str, api.Json>>
fun sections(entries: kotlin.collections.List<kotlin.Pair<rust2.std.Str, api.Json>>): kotlin.collections.List<kotlin.Pair<rust2.std.Str, api.Json>>
fun now(): api.Instant
fun later(at: api.Instant, by: rust2.std.Duration): api.Instant
fun since(later: api.Instant, earlier: api.Instant): rust2.std.Duration
fun hasInstant(at: api.Instant?): kotlin.Boolean
fun louder(filter: api.Level?): api.Level?
fun spell(filter: api.Level?): rust2.std.Str
val GREETINGS: kotlin.collections.List<rust2.std.Str>
val PRIMES: kotlin.UIntArray
fun numbered(names: kotlin.collections.List<rust2.std.Str>): kotlin.collections.List<api.Counter>
@kotlin.jvm.JvmName("nexts-kotlin") fun nexts(v4: rust2.std.SocketAddrV4, v6: rust2.std.SocketAddrV6): kotlin.Pair<rust2.std.SocketAddrV4, rust2.std.SocketAddrV6>
@kotlin.jvm.JvmName("nextIps-kotlin") fun nextIps(v4: rust2.std.Ipv4Addr, v6: rust2.std.Ipv6Addr): kotlin.Pair<rust2.std.Ipv4Addr, rust2.std.Ipv6Addr>
fun flip(ip: rust2.std.IpAddr): rust2.std.IpAddr
fun reasons(pairs: kotlin.collections.List<kotlin.Pair<api.Counter, api.Refusal>>, last: kotlin.Pair<api.Counter, api.Refusal>?): rust2.std.Str
@kotlin.jvm.JvmName("excuse-kotlin") fun excuse(note: rust2.std.Bytes, entry: kotlin.Pair<rust2.std.Bytes, api.Refusal>): rust2.std.USize
fun relay(log: api.Log, refusals: kotlin.collections.List<api.Refusal>): kotlin.UInt
@kotlin.jvm.Throws(RefusalException::class) fun refuse(reason: rust2.std.Arg<rust2.std.Str>): kotlin.UInt
@kotlin.jvm.JvmName("jam") @kotlin.jvm.Throws(FaultException::class) fun jam(n: kotlin.UInt): kotlin.UInt
fun platform(): api.Platform
fun pointerBits(platform: api.Platform): kotlin.UInt
fun sameLabelled(labelled: api.Labelled): api.Labelled
fun placement(): api.Placement
fun isFamily(family: api.Family): kotlin.Boolean
fun wasmOnly(): kotlin.UInt
@kotlin.jvm.Throws(ErrorException::class) fun wasmTake(counter: api.Counter): kotlin.ULong
fun wasmLog(log: api.Log)
fun boothCount(booth: api.Booth): kotlin.ULong
fun page(): api.Page
fun beats(beat: api.Beat): kotlin.UInt
fun paired(f: () -> kotlin.UByte, fUnwind: () -> kotlin.UByte): kotlin.UByte
fun same(a: kotlin.Double, b: kotlin.Double): kotlin.Int
fun errno(): kotlin.Int
@kotlin.jvm.JvmName("assert_") fun assert(holds: kotlin.Boolean): kotlin.Boolean
@kotlin.jvm.JvmName("offsetof") fun offsetof(field: kotlin.UByte): kotlin.UByte
@kotlin.jvm.Throws(ErrorException::class) fun returnValues(point: RefMut<api.Point>, fail: kotlin.Boolean): kotlin.Triple<rust2.std.Str, api.Tuple4<kotlin.UByte, kotlin.Short, kotlin.UInt, kotlin.ULong>?, kotlin.collections.List<rust2.std.Bytes>>
@kotlin.jvm.Throws(ErrorException::class) fun returnMoved(counter: api.Counter, fail: kotlin.Boolean): api.Counter
fun nonZeros(): api.NonZeros
fun describeNonZeros(nonZeros: api.NonZeros): rust2.std.Str
@kotlin.jvm.JvmName("nextHop") fun nextHop(hop: rust2.std.NonZeroU64?): rust2.std.NonZeroU64?
@kotlin.jvm.JvmName("fartherHop-kotlin") fun fartherHop(hops: api.PairNonZeroU16): rust2.std.NonZeroU16
fun wexitstatus(status: kotlin.Int): kotlin.Int
fun sameDuration(v: rust2.std.Duration): rust2.std.Duration
@kotlin.jvm.JvmName("sameU64") fun sameU64(v: kotlin.ULong): kotlin.ULong
@kotlin.jvm.JvmName("sameUsize-kotlin") fun sameUsize(v: rust2.std.USize): rust2.std.USize
@kotlin.jvm.JvmName("sameIsize-kotlin") fun sameIsize(v: rust2.std.ISize): rust2.std.ISize
fun sameU128(v: rust2.std.U128): rust2.std.U128
@kotlin.jvm.JvmName("sameChar-kotlin") fun sameChar(v: rust2.std.Scalar): rust2.std.Scalar
fun sameString(v: rust2.std.Str): rust2.std.Str
fun samePath(v: rust2.std.PathBuf): rust2.std.PathBuf
fun sameSocketAddr(v: rust2.std.SocketAddr): rust2.std.SocketAddr
@kotlin.jvm.JvmName("sameSocketAddrV4-kotlin") fun sameSocketAddrV4(v: rust2.std.SocketAddrV4): rust2.std.SocketAddrV4
fun sameSocketAddrV6(v: rust2.std.SocketAddrV6): rust2.std.SocketAddrV6
fun sameIpAddr(v: rust2.std.IpAddr): rust2.std.IpAddr
fun unescaped(text: Ref<Str>): rust2.std.Str
suspend fun unescapedLater(text: Ref<Str>): rust2.std.Str
suspend fun unescapedMaybe(text: rust2.std.Str?): rust2.std.Str?
fun unzeroed(bytes: Ref<Bytes>): rust2.std.Bytes
@kotlin.jvm.JvmName("deprecated") fun deprecated(note: kotlin.UByte): kotlin.UByte
@kotlin.jvm.JvmName("deprecated_") fun deprecated_(note: kotlin.UByte): kotlin.UByte
@kotlin.jvm.JvmName("all") fun all(note: kotlin.UByte): kotlin.UByte
@kotlin.jvm.JvmName("all_") fun all_(note: kotlin.UByte): kotlin.UByte
@kotlin.Deprecated("") fun knob(dial: api.Dial): api.Knob
@kotlin.Deprecated("read its `level`") suspend fun levelLater(dial: api.Dial): kotlin.ULong
@kotlin.jvm.Throws(ErrorException::class) fun turned(dial: api.Dial, turner: api.Turner): api.Dial
@kotlin.jvm.JvmName("undone") fun undone(undo: api.Undo, n: kotlin.UInt): kotlin.UInt
fun unwound(): kotlin.UInt
@kotlin.jvm.JvmName("measured-kotlin") fun measured(f: () -> rust2.std.USize): rust2.std.USize
@kotlin.jvm.JvmName("negated-kotlin") fun negated(f: () -> rust2.std.ISize): rust2.std.ISize
@kotlin.jvm.JvmName("lettered-kotlin") fun lettered(f: () -> rust2.std.Scalar): rust2.std.Scalar
@kotlin.jvm.JvmName("letteredSoon-kotlin") suspend fun letteredSoon(local: api.Local?, f: () -> rust2.std.Scalar): rust2.std.Scalar
@kotlin.jvm.JvmName("letteredLater-kotlin") suspend fun letteredLater(local: api.Local?, f: () -> rust2.std.Scalar): rust2.std.Scalar
@kotlin.jvm.JvmName("letteredWithLocal-kotlin") suspend fun letteredWithLocal(f: (api.Local) -> rust2.std.Scalar): rust2.std.Scalar
@kotlin.jvm.JvmName("bumped-kotlin") fun bumped(n: RefMut<kotlin.UInt>, f: () -> rust2.std.Scalar): rust2.std.Scalar
@kotlin.jvm.JvmName("stretched-kotlin") fun stretched(stretch: api.Stretch): rust2.std.USize
@kotlin.jvm.JvmName("halve") @kotlin.jvm.Throws(rust2.std.UnitException::class) fun halve(v: kotlin.UInt): kotlin.UInt
fun sharedPinboard(): api.Pinboard
fun isSharedPinboard(pinboard: api.Pinboard, text: rust2.std.Arg<rust2.std.Str>): kotlin.Boolean
fun sharedGauge(): api.Gauge
@kotlin.jvm.JvmName("isSharedGauge") fun isSharedGauge(gauge: api.Gauge, level: kotlin.ULong): kotlin.Boolean
fun doubledResults(results: kotlin.collections.List<rust2.std.Result<kotlin.UInt, rust2.std.Str>>): kotlin.collections.List<rust2.std.Result<kotlin.UInt, rust2.std.Str>>
@kotlin.jvm.JvmName("results") fun results(n: kotlin.UInt): kotlin.collections.List<rust2.std.Result<kotlin.UInt, rust2.std.Str>>
fun described(results: kotlin.collections.List<rust2.std.Result<kotlin.UInt, rust2.std.Str>>): rust2.std.Str
@kotlin.jvm.JvmName("given") fun given(v: rust2.std.Option<kotlin.UInt>?): rust2.std.Str
@kotlin.jvm.JvmName("spelled") fun spelled(n: kotlin.UInt): rust2.std.Option<rust2.std.Str>?
@kotlin.jvm.JvmName("sumThree") fun sumThree(v: kotlin.UShortArray): kotlin.UInt
fun sumPairs(v: kotlin.collections.List<kotlin.UIntArray>): kotlin.ULong
fun sumTriples(v: kotlin.collections.List<kotlin.UIntArray>): kotlin.ULong
fun negatedWide(v: rust2.std.I128): rust2.std.I128
fun wordCounts(text: rust2.std.Arg<rust2.std.Str>): kotlin.collections.Map<rust2.std.Str, kotlin.UInt>
fun countOf(counts: kotlin.collections.Map<rust2.std.Str, kotlin.UInt>, word: rust2.std.Arg<rust2.std.Str>): kotlin.UInt
@kotlin.jvm.JvmName("grid") fun grid(n: kotlin.UInt): api.Grid
fun sameGrid(a: api.Grid, b: api.Grid): kotlin.Boolean
fun doubledCounts(counts: kotlin.collections.Map<kotlin.UInt, kotlin.UInt>): kotlin.collections.Map<kotlin.UInt, kotlin.UInt>
fun fallen(): rust2.std.Str
fun internedName(name: rust2.std.StaticStr): rust2.std.Str
fun firstWord(text: Ref<Str>): BorrowedStr
@kotlin.jvm.JvmName("head") fun head(bytes: Ref<Bytes>, n: kotlin.UInt): BorrowedBytes
@kotlin.jvm.Throws(BorrowedBookException::class) fun catalog(first: api.BookRef, second: api.BookRef, fail: kotlin.Boolean): kotlin.Triple<api.BorrowedBook, api.BorrowedBook?, kotlin.UInt>
fun pairMut(shelf: api.ShelfRefMut): kotlin.Pair<api.BorrowedBookMut, api.BorrowedBookMut>
suspend fun readLater(book: api.BookRefMut, other: api.BookRef, first: api.LeafRef, second: api.LeafRef): kotlin.UInt
fun thicker(a: api.BookRef, b: api.BookRef): api.BorrowedBook
fun classic(): api.BorrowedBook
fun firstOver(shelf: api.ShelfRef, than: api.BookRef): api.BorrowedBook
fun sharedKeys(): kotlin.collections.Set<api.Key>
fun sharedKeyMap(): kotlin.collections.Map<api.Key, kotlin.UInt>
fun hasEntry(keys: Ref<api.RustHashSetPathEntry>, key: api.PathEntry): kotlin.Boolean
fun readWord(word: Ref<api.Word>): kotlin.UInt
fun wordView(word: Ref<api.Word>): Ref<api.Word>
fun labelName(label: Ref<api.Label>): Ref<api.RustString>
fun textOf(name: Ref<api.RustString>): BorrowedStr
fun suffix(points: Ref<kotlin.collections.List<api.Point>>): Ref<kotlin.collections.List<api.Point>>
fun pointsView(points: Ref<api.RustVecPoint>): Ref<kotlin.collections.List<api.Point>>
fun cowWords(label: rust2.std.Arg<api.Label>): kotlin.collections.List<rust2.std.Str>
@kotlin.jvm.JvmName("firstTicket-kotlin") fun firstTicket(items: Ref<kotlin.collections.List<api.Ticket>>, fallback: api.Ticket): api.Ticket
fun renameLabel(label: RefMut<api.Label>, name: rust2.std.Str)
fun arrayView(input: Ref<ArrayU8x3>): BorrowedBytes
fun vecView(input: Ref<api.RustVecU8>): BorrowedBytes
fun bytesView(input: Ref<api.RustBytes>): BorrowedBytes
@kotlin.jvm.JvmName("crowded-kotlin") fun crowded(reading: api.Reading, a: api.Stamp, b: api.Stamp, n0: kotlin.ULong, n1: kotlin.ULong, n2: kotlin.ULong, n3: kotlin.ULong, n4: kotlin.ULong, n5: kotlin.ULong, n6: kotlin.ULong, n7: kotlin.ULong, n8: kotlin.ULong, n9: kotlin.ULong, n10: kotlin.ULong, n11: kotlin.ULong, n12: kotlin.ULong, n13: kotlin.ULong, n14: kotlin.ULong, n15: kotlin.ULong, n16: kotlin.ULong, n17: kotlin.ULong, n18: kotlin.ULong, n19: kotlin.ULong, n20: kotlin.ULong, n21: kotlin.ULong, n22: kotlin.ULong, n23: kotlin.ULong, n24: kotlin.ULong, n25: kotlin.ULong, n26: kotlin.ULong, n27: kotlin.ULong, n28: kotlin.ULong, n29: kotlin.ULong, n30: kotlin.ULong, n31: kotlin.ULong, n32: kotlin.ULong, n33: kotlin.ULong, n34: kotlin.ULong, n35: kotlin.ULong, n36: kotlin.ULong, n37: kotlin.ULong, n38: kotlin.ULong, n39: kotlin.ULong, n40: kotlin.ULong, n41: kotlin.ULong, n42: kotlin.ULong, n43: kotlin.ULong, n44: kotlin.ULong, n45: kotlin.ULong, n46: kotlin.ULong, n47: kotlin.ULong, n48: kotlin.ULong, n49: kotlin.ULong, n50: kotlin.ULong, n51: kotlin.ULong, n52: kotlin.ULong, n53: kotlin.ULong, n54: kotlin.ULong, n55: kotlin.ULong, n56: kotlin.ULong, n57: kotlin.ULong, n58: kotlin.ULong, n59: kotlin.ULong, n60: kotlin.ULong, n61: kotlin.ULong, n62: kotlin.ULong, n63: kotlin.ULong, n64: kotlin.ULong, n65: kotlin.ULong, n66: kotlin.ULong, n67: kotlin.ULong, n68: kotlin.ULong, n69: kotlin.ULong, n70: kotlin.ULong, n71: kotlin.ULong, n72: kotlin.ULong, n73: kotlin.ULong, n74: kotlin.ULong, n75: kotlin.ULong, n76: kotlin.ULong, n77: kotlin.ULong, n78: kotlin.ULong, n79: kotlin.ULong, n80: kotlin.ULong, n81: kotlin.ULong, n82: kotlin.ULong, n83: kotlin.ULong, n84: kotlin.ULong, n85: kotlin.ULong, n86: kotlin.ULong, n87: kotlin.ULong, n88: kotlin.ULong, n89: kotlin.ULong, n90: kotlin.ULong, n91: kotlin.ULong, n92: kotlin.ULong, n93: kotlin.ULong, n94: kotlin.ULong, n95: kotlin.ULong, n96: kotlin.ULong, n97: kotlin.ULong, n98: kotlin.ULong, n99: kotlin.ULong, n100: kotlin.ULong, n101: kotlin.ULong, n102: kotlin.ULong, n103: kotlin.ULong, n104: kotlin.ULong, n105: kotlin.ULong, n106: kotlin.ULong, n107: kotlin.ULong, n108: kotlin.ULong, n109: kotlin.ULong, n110: kotlin.ULong, n111: kotlin.ULong, n112: kotlin.ULong, n113: kotlin.ULong, n114: kotlin.ULong, n115: kotlin.ULong, n116: kotlin.ULong, n117: kotlin.ULong, n118: kotlin.ULong): kotlin.ULong
@kotlin.jvm.JvmName("crammed") fun crammed(a: api.Moment, b: api.Moment, n0: kotlin.ULong, n1: kotlin.ULong, n2: kotlin.ULong, n3: kotlin.ULong, n4: kotlin.ULong, n5: kotlin.ULong, n6: kotlin.ULong, n7: kotlin.ULong, n8: kotlin.ULong, n9: kotlin.ULong, n10: kotlin.ULong, n11: kotlin.ULong, n12: kotlin.ULong, n13: kotlin.ULong, n14: kotlin.ULong, n15: kotlin.ULong, n16: kotlin.ULong, n17: kotlin.ULong, n18: kotlin.ULong, n19: kotlin.ULong, n20: kotlin.ULong, n21: kotlin.ULong, n22: kotlin.ULong, n23: kotlin.ULong, n24: kotlin.ULong, n25: kotlin.ULong, n26: kotlin.ULong, n27: kotlin.ULong, n28: kotlin.ULong, n29: kotlin.ULong, n30: kotlin.ULong, n31: kotlin.ULong, n32: kotlin.ULong, n33: kotlin.ULong, n34: kotlin.ULong, n35: kotlin.ULong, n36: kotlin.ULong, n37: kotlin.ULong, n38: kotlin.ULong, n39: kotlin.ULong, n40: kotlin.ULong, n41: kotlin.ULong, n42: kotlin.ULong, n43: kotlin.ULong, n44: kotlin.ULong, n45: kotlin.ULong, n46: kotlin.ULong, n47: kotlin.ULong, n48: kotlin.ULong, n49: kotlin.ULong, n50: kotlin.ULong, n51: kotlin.ULong, n52: kotlin.ULong, n53: kotlin.ULong, n54: kotlin.ULong, n55: kotlin.ULong, n56: kotlin.ULong, n57: kotlin.ULong, n58: kotlin.ULong, n59: kotlin.ULong, n60: kotlin.ULong, n61: kotlin.ULong, n62: kotlin.ULong, n63: kotlin.ULong, n64: kotlin.ULong, n65: kotlin.ULong, n66: kotlin.ULong, n67: kotlin.ULong, n68: kotlin.ULong, n69: kotlin.ULong, n70: kotlin.ULong, n71: kotlin.ULong, n72: kotlin.ULong, n73: kotlin.ULong, n74: kotlin.ULong, n75: kotlin.ULong, n76: kotlin.ULong, n77: kotlin.ULong, n78: kotlin.ULong, n79: kotlin.ULong, n80: kotlin.ULong, n81: kotlin.ULong, n82: kotlin.ULong, n83: kotlin.ULong, n84: kotlin.ULong, n85: kotlin.ULong, n86: kotlin.ULong, n87: kotlin.ULong, n88: kotlin.ULong, n89: kotlin.ULong, n90: kotlin.ULong, n91: kotlin.ULong, n92: kotlin.ULong, n93: kotlin.ULong, n94: kotlin.ULong, n95: kotlin.ULong, n96: kotlin.ULong, n97: kotlin.ULong, n98: kotlin.ULong, n99: kotlin.ULong, n100: kotlin.ULong, n101: kotlin.ULong, n102: kotlin.ULong, n103: kotlin.ULong, n104: kotlin.ULong, n105: kotlin.ULong, n106: kotlin.ULong, n107: kotlin.ULong, n108: kotlin.ULong, n109: kotlin.ULong, n110: kotlin.ULong, n111: kotlin.ULong, n112: kotlin.ULong, n113: kotlin.ULong, n114: kotlin.ULong, n115: kotlin.ULong, n116: kotlin.ULong, n117: kotlin.ULong, n118: kotlin.ULong, n119: kotlin.ULong, n120: kotlin.ULong, n121: kotlin.ULong, n122: kotlin.ULong, n123: kotlin.ULong): kotlin.ULong
fun pathKeys(keys: kotlin.collections.Set<rust2.std.PathKey>): kotlin.collections.Set<rust2.std.PathKey>
fun pathEntries(keys: kotlin.collections.Set<rust2.std.Key<api.PathEntry>>): kotlin.collections.Set<rust2.std.Key<api.PathEntry>>
fun pathSets(keys: kotlin.collections.Set<rust2.std.BTreeSetKey<rust2.std.PathKey>>): kotlin.collections.Set<rust2.std.BTreeSetKey<rust2.std.PathKey>>
fun pathMaps(keys: kotlin.collections.Set<rust2.std.BTreeMapKey<rust2.std.PathKey, kotlin.UInt>>): kotlin.collections.Set<rust2.std.BTreeMapKey<rust2.std.PathKey, kotlin.UInt>>
fun pathTree(keys: kotlin.collections.List<kotlin.Pair<rust2.std.PathBuf, kotlin.UInt>>): kotlin.collections.List<kotlin.Pair<rust2.std.PathBuf, kotlin.UInt>>
fun pathMembers(keys: kotlin.collections.List<rust2.std.PathBuf>): kotlin.collections.List<rust2.std.PathBuf>
fun keyFields(keys: kotlin.collections.Set<rust2.std.Key<api.KeyFields>>): kotlin.collections.Set<rust2.std.Key<api.KeyFields>>
fun taggedMap(keys: kotlin.collections.Map<rust2.std.Key<api.Tagged>, kotlin.UInt>): kotlin.collections.Map<rust2.std.Key<api.Tagged>, kotlin.UInt>
fun taggedTree(keys: kotlin.collections.List<api.Tagged>): kotlin.collections.List<api.Tagged>
fun taggedKeys(keys: kotlin.collections.Set<rust2.std.BTreeSetKey<rust2.std.Key<api.Tagged>>>): kotlin.collections.Set<rust2.std.BTreeSetKey<rust2.std.Key<api.Tagged>>>
fun taggedOuters(keys: kotlin.collections.Set<rust2.std.Key<api.TaggedOuter>>): kotlin.collections.Set<rust2.std.Key<api.TaggedOuter>>
fun tagChoices(keys: kotlin.collections.Set<rust2.std.Key<api.TagChoice>>): kotlin.collections.Set<rust2.std.Key<api.TagChoice>>
fun tagAliases(keys: kotlin.collections.Set<rust2.std.Key<api.TagAlias>>): kotlin.collections.Set<rust2.std.Key<api.TagAlias>>
fun tagPairs(keys: kotlin.collections.Set<rust2.std.Key<kotlin.Pair<api.Tagged?, api.ArrayTaggedx2>>>): kotlin.collections.Set<rust2.std.Key<kotlin.Pair<api.Tagged?, api.ArrayTaggedx2>>>
fun keyArrays(keys: kotlin.collections.Set<api.ArrayU32x2>): kotlin.collections.Set<api.ArrayU32x2>
fun keyPoints(keys: kotlin.collections.Set<rust2.std.Key<kotlin.collections.List<api.ArrayU32x2?>>>): kotlin.collections.Set<rust2.std.Key<kotlin.collections.List<api.ArrayU32x2?>>>
fun keyLimits(keys: kotlin.collections.Set<api.BoundsU64>): kotlin.collections.Set<api.BoundsU64>
fun keyNested(keys: kotlin.collections.Set<rust2.std.BTreeSetKey<rust2.std.BTreeMapKey<api.ArrayU32x2, rust2.std.PathKey>>>): kotlin.collections.Set<rust2.std.BTreeSetKey<rust2.std.BTreeMapKey<api.ArrayU32x2, rust2.std.PathKey>>>
fun keyTrees(keys: kotlin.collections.Set<rust2.std.BTreeSetKey<rust2.std.BTreeSetKey<kotlin.UInt>>>): kotlin.collections.Set<rust2.std.BTreeSetKey<rust2.std.BTreeSetKey<kotlin.UInt>>>
fun keyVectors(keys: kotlin.collections.Set<rust2.std.BTreeSetKey<rust2.std.Key<kotlin.UIntArray>>>): kotlin.collections.Set<rust2.std.BTreeSetKey<rust2.std.Key<kotlin.UIntArray>>>
fun keySequences(keys: kotlin.collections.Set<rust2.std.Key<kotlin.Pair<rust2.std.BTreeSetKey<rust2.std.Str>, kotlin.collections.List<rust2.std.Str>>>>): kotlin.collections.Set<rust2.std.Key<kotlin.Pair<rust2.std.BTreeSetKey<rust2.std.Str>, kotlin.collections.List<rust2.std.Str>>>>
fun keyBlocks(keys: kotlin.collections.Set<rust2.std.Key<kotlin.UIntArray>>): kotlin.collections.Set<rust2.std.Key<kotlin.UIntArray>>
fun cellMap(keys: kotlin.collections.Map<api.Cell, kotlin.UInt>): kotlin.collections.Map<api.Cell, kotlin.UInt>
fun keyBytes(keys: kotlin.collections.Set<rust2.std.Key<rust2.std.Bytes>>): kotlin.collections.Set<rust2.std.Key<rust2.std.Bytes>>
fun keyFixed(keys: kotlin.collections.Set<ArrayU8x4>): kotlin.collections.Set<ArrayU8x4>
fun keySockets(keys: kotlin.collections.Set<rust2.std.SocketAddr>): kotlin.collections.Set<rust2.std.SocketAddr>
fun keySocketsV4(keys: kotlin.collections.Set<rust2.std.SocketAddrV4>): kotlin.collections.Set<rust2.std.SocketAddrV4>
fun keySocketsV6(keys: kotlin.collections.Set<rust2.std.SocketAddrV6>): kotlin.collections.Set<rust2.std.SocketAddrV6>
fun keyIps(keys: kotlin.collections.Set<rust2.std.IpAddr>): kotlin.collections.Set<rust2.std.IpAddr>
fun keyRanges(keys: kotlin.collections.Set<api.RangeU32>): kotlin.collections.Set<api.RangeU32>
fun keyBounds(keys: kotlin.collections.Set<api.BoundU64>): kotlin.collections.Set<api.BoundU64>
fun keyNumbers(keys: kotlin.collections.Set<api.Tuple4<rust2.std.Duration, rust2.std.NonZeroU32, rust2.std.U128, rust2.std.I128>>): kotlin.collections.Set<api.Tuple4<rust2.std.Duration, rust2.std.NonZeroU32, rust2.std.U128, rust2.std.I128>>
fun keyTuple(keys: kotlin.collections.Set<rust2.std.Key<api.Tuple4<kotlin.UIntArray, rust2.std.Option<kotlin.UInt>?, rust2.std.Result<kotlin.UInt, rust2.std.Str>, rust2.std.SocketAddr>>>): kotlin.collections.Set<rust2.std.Key<api.Tuple4<kotlin.UIntArray, rust2.std.Option<kotlin.UInt>?, rust2.std.Result<kotlin.UInt, rust2.std.Str>, rust2.std.SocketAddr>>>
fun keyHandles(keys: kotlin.collections.Set<api.Key>): kotlin.collections.Set<api.Key>
fun keyHandleMap(keys: kotlin.collections.Map<api.Key, kotlin.UInt>): kotlin.collections.Map<api.Key, kotlin.UInt>
fun keyHandleLists(keys: kotlin.collections.Set<rust2.std.Key<kotlin.collections.List<api.Key>>>): kotlin.collections.Set<rust2.std.Key<kotlin.collections.List<api.Key>>>
fun keyHandlePairs(keys: kotlin.collections.Set<rust2.std.Key<api.Tuple2<api.Key, kotlin.UIntArray>>>): kotlin.collections.Set<rust2.std.Key<api.Tuple2<api.Key, kotlin.UIntArray>>>
fun keyBags(keys: kotlin.collections.Set<api.KeyBag>): kotlin.collections.Set<api.KeyBag>
fun copyKeys(keys: kotlin.collections.Set<api.KeyRef>): kotlin.collections.Set<api.KeyRef>
fun idKeys(keys: kotlin.collections.Set<rust2.std.Key<api.IdKey>>): kotlin.collections.Set<rust2.std.Key<api.IdKey>>
fun uniqueKeys(keys: kotlin.collections.Set<api.UniqueKey>): kotlin.collections.Set<api.UniqueKey>
fun uniqueMap(keys: kotlin.collections.Map<api.UniqueKey, kotlin.UInt>): kotlin.collections.Map<api.UniqueKey, kotlin.UInt>
fun uniqueLists(keys: kotlin.collections.Set<rust2.std.Key<kotlin.collections.List<api.UniqueKey>>>): kotlin.collections.Set<rust2.std.Key<kotlin.collections.List<api.UniqueKey>>>
fun uniqueTrees(keys: kotlin.collections.Set<rust2.std.BTreeSetKey<api.UniqueKey>>): kotlin.collections.Set<rust2.std.BTreeSetKey<api.UniqueKey>>
fun jniOne(): kotlin.UInt
@kotlin.jvm.JvmName("polarPoint") fun polarPoint(distance: kotlin.UInt): api.PolarPoint?
@kotlin.jvm.JvmName("macrosStreamed") fun macrosStreamed(streams: api.MacrosStreams, errno: kotlin.UByte): kotlin.UInt
fun clashAny(typeUrl: rust2.std.Str): api.ClashAny
@kotlin.jvm.JvmName("clashCandidate") fun clashCandidate(at: kotlin.UByte): api.ClashCandidate
@kotlin.jvm.JvmName("clashIgnore") fun clashIgnore(arg0: kotlin.UByte, arg1: kotlin.UByte, arg2: kotlin.UByte): kotlin.UByte
fun clashEmpty(): api.ClashEmptyString
fun clashDescribed(described: api.ClashDescribed): kotlin.UInt
fun clashWaited(source: api.ClashSource): kotlin.UByte
fun clashUnderscored(underscored: api.ClashUnderscored, op: api.ClashOp, change: api.ClashChange): kotlin.UInt
fun clashUnderscoredNext(underscored: api.ClashUnderscored, change: api.ClashChange): kotlin.Pair<api.ClashUnderscored, api.ClashChange>
fun clashErased(eraser: api.ClashEraser): kotlin.UInt
@kotlin.jvm.JvmName("clashNotches") fun clashNotches(n: kotlin.UInt): kotlin.collections.List<api.ClashNotch>
@kotlin.jvm.JvmName("clashShifted") fun clashShifted(at: kotlin.UByte, shift: api.ClashShift): kotlin.UByte
fun clashCounted(count: api.ClashCount): kotlin.UInt
fun clashErase_(): kotlin.UByte
fun clashErase(): kotlin.UByte
fun clashLend_(store: api.ClashStore?): kotlin.UInt
fun clashLend(): kotlin.UInt
@kotlin.jvm.JvmName("clashRun") fun clashRun(work2: () -> kotlin.UByte, work: kotlin.UByte): kotlin.UInt
@kotlin.jvm.Throws(kotlincollectionsListClashToneException::class) fun clashAudible(tone: api.ClashTone): api.ClashTone
fun clashNested(a: kotlin.Pair<kotlin.Pair<kotlin.UByte, kotlin.UShort>, kotlin.UInt>?, b: api.Tuple1<kotlin.Triple<kotlin.UByte, kotlin.UShort, kotlin.UInt>>?): kotlin.UInt
fun clashAudioEncoderFinish(): kotlin.UByte
fun clashAudioEncoderFinish_(): kotlin.UByte
fun emitFromThread(log: api.Log, lines: rust2.std.Bytes): kotlin.UInt
suspend fun emitLater(log: api.Log, lines: rust2.std.Bytes): kotlin.UInt
fun logReleased(log: api.Log, line: rust2.std.Str)
fun releaseLogs()
suspend fun logOnDrop(log: api.Log)
suspend fun pendHolding(token: api.Token)
fun logWaker(log: api.Log): rust2.std.Waker
fun hook(f: () -> kotlin.Unit)
fun unhook()
@kotlin.jvm.JvmName("copy_bytes") fun Ref<api.RustBytes>.copy(): rust2.std.Bytes
fun rust2.std.Bytes.asRefBytes(): Ref<api.RustBytes>
@kotlin.jvm.JvmName("copy_vec_u8") fun Ref<api.RustVecU8>.copy(): rust2.std.Bytes
fun rust2.std.Bytes.asRefVecU8(): Ref<api.RustVecU8>
@kotlin.jvm.JvmName("copy_array_u8_3") fun Ref<ArrayU8x3>.copy(): ArrayU8x3
fun ArrayU8x3.asRef(): Ref<ArrayU8x3>
@kotlin.jvm.JvmName("copy_slice_Ticket") fun Ref<kotlin.collections.List<api.Ticket>>.copy(): kotlin.collections.List<api.Ticket>
@kotlin.jvm.JvmName("asRef_slice_Ticket") fun kotlin.collections.List<api.Ticket>.asRef(): Ref<kotlin.collections.List<api.Ticket>>
@kotlin.jvm.JvmName("copy_vec_Point") fun Ref<api.RustVecPoint>.copy(): kotlin.collections.List<api.Point>
@kotlin.jvm.JvmName("asRefVecPoint") fun kotlin.collections.List<api.Point>.asRefVecPoint(): Ref<api.RustVecPoint>
@kotlin.jvm.JvmName("copy_Word") fun Ref<api.Word>.copy(): api.Word
fun api.Word.asRef(): Ref<api.Word>
@kotlin.jvm.JvmName("asRefHashSetPathEntry") fun kotlin.collections.Set<rust2.std.Key<api.PathEntry>>.asRefHashSetPathEntry(): Ref<api.RustHashSetPathEntry>
@kotlin.jvm.JvmName("copy_slice_bytes") fun Ref<api.RustSliceBytes>.copy(): kotlin.collections.List<rust2.std.Bytes>
@kotlin.jvm.JvmName("asRefSliceBytes") fun kotlin.collections.List<rust2.std.Bytes>.asRefSliceBytes(): Ref<api.RustSliceBytes>
@kotlin.jvm.JvmName("copy_slice_i64") fun Ref<kotlin.LongArray>.copy(): kotlin.LongArray
@kotlin.jvm.JvmName("asRef_slice_i64") fun kotlin.LongArray.asRef(): Ref<kotlin.LongArray>
@kotlin.jvm.JvmName("copy_slice_u32") fun Ref<kotlin.UIntArray>.copy(): kotlin.UIntArray
@kotlin.jvm.JvmName("asRef_slice_u32") fun kotlin.UIntArray.asRef(): Ref<kotlin.UIntArray>
@kotlin.jvm.JvmName("copy_Point") fun Ref<api.Point>.copy(): api.Point
fun api.Point.asMut(): RefMut<api.Point>
@kotlin.jvm.JvmName("copy_tuple_vec_u8_u32") fun Ref<api.RustTupleVecU8U32>.copy(): kotlin.Pair<rust2.std.Bytes, kotlin.UInt>
@kotlin.jvm.JvmName("component1_tuple_vec_u8_u32") operator fun Ref<api.RustTupleVecU8U32>.component1(): rust2.std.Bytes
@kotlin.jvm.JvmName("component2_tuple_vec_u8_u32") operator fun Ref<api.RustTupleVecU8U32>.component2(): kotlin.UInt
fun kotlin.Pair<rust2.std.Bytes, kotlin.UInt>.asMutTupleVecU8U32(): RefMut<api.RustTupleVecU8U32>
@kotlin.jvm.JvmName("copy_Event") fun Ref<api.Event>.copy(): api.Event
fun api.Event.asRef(): Ref<api.Event>
@kotlin.jvm.JvmName("copy_slice_ByteFields") fun Ref<kotlin.collections.List<api.ByteFields>>.copy(): kotlin.collections.List<api.ByteFields>
@kotlin.jvm.JvmName("asRef_slice_ByteFields") fun kotlin.collections.List<api.ByteFields>.asRef(): Ref<kotlin.collections.List<api.ByteFields>>
@kotlin.jvm.JvmName("copy_ByteFields") fun Ref<api.ByteFields>.copy(): api.ByteFields
fun api.ByteFields.asRef(): Ref<api.ByteFields>
@kotlin.jvm.JvmName("copy_slice_Fudged") fun Ref<kotlin.collections.List<api.Fudged>>.copy(): kotlin.collections.List<api.Fudged>
fun api.Parcel.intoRef(): Ref<api.Parcel>
@kotlin.jvm.JvmName("copy_slice_Seat") fun Ref<kotlin.collections.List<api.Seat>>.copy(): kotlin.collections.List<api.Seat>
@kotlin.jvm.JvmName("intoRef_slice_Seat") fun kotlin.collections.List<api.Seat>.intoRef(): Ref<kotlin.collections.List<api.Seat>>
@kotlin.jvm.JvmName("copy_tuple_vec_u8") fun Ref<api.RustTupleVecU8>.copy(): api.Tuple1<rust2.std.Bytes>
@kotlin.jvm.JvmName("component1_tuple_vec_u8") operator fun Ref<api.RustTupleVecU8>.component1(): rust2.std.Bytes
fun api.Tuple1<rust2.std.Bytes>.asRefTupleVecU8(): Ref<api.RustTupleVecU8>
@kotlin.jvm.JvmName("copy_Span") fun Ref<api.Span>.copy(): api.Span
fun api.Span.asRef(): Ref<api.Span>
@kotlin.jvm.JvmName("copy_option_Reading") fun Ref<api.RustOptionReading>.copy(): api.Reading?
@kotlin.jvm.JvmName("asMutOptionReading") fun api.Reading?.asMutOptionReading(): RefMut<api.RustOptionReading>
@kotlin.jvm.JvmName("copy_set_Rung") fun Ref<api.RustSetRung>.copy(): kotlin.collections.List<api.Rung>
@kotlin.jvm.JvmName("asRefSetRung") fun kotlin.collections.List<api.Rung>.asRefSetRung(): Ref<api.RustSetRung>
@kotlin.jvm.JvmName("copy_slice_Label") fun Ref<kotlin.collections.List<api.Label>>.copy(): kotlin.collections.List<api.Label>
@kotlin.jvm.JvmName("copy_slice_string") fun Ref<kotlin.collections.List<rust2.std.Str>>.copy(): kotlin.collections.List<rust2.std.Str>
@kotlin.jvm.JvmName("asRef_slice_string") fun kotlin.collections.List<rust2.std.Str>.asRef(): Ref<kotlin.collections.List<rust2.std.Str>>
@kotlin.jvm.JvmName("copy_slice_Point") fun Ref<kotlin.collections.List<api.Point>>.copy(): kotlin.collections.List<api.Point>
@kotlin.jvm.JvmName("asRef_slice_Point") fun kotlin.collections.List<api.Point>.asRef(): Ref<kotlin.collections.List<api.Point>>
@kotlin.jvm.JvmName("copy_string") fun Ref<api.RustString>.copy(): rust2.std.Str
fun rust2.std.Str.asRefString(): Ref<api.RustString>
@kotlin.jvm.JvmName("copy_Lamp") fun Ref<api.Lamp>.copy(): api.Lamp
fun api.Lamp.asMut(): RefMut<api.Lamp>
@kotlin.jvm.JvmName("Lamp_toggle") fun RefMut<api.Lamp>.toggle(): kotlin.Boolean
@kotlin.jvm.JvmName("copy_u32") fun Ref<kotlin.UInt>.copy(): kotlin.UInt
@kotlin.jvm.JvmName("asMut_u32") fun kotlin.UInt.asMut(): RefMut<kotlin.UInt>
@kotlin.jvm.JvmName("copy_Clash") fun Ref<api.Clash>.copy(): api.Clash
fun api.Clash.asRef(): Ref<api.Clash>
@kotlin.jvm.JvmName("Clash_point") fun Ref<api.Clash>.point(): api.Point?
@kotlin.jvm.JvmName("Clash_bytes") fun Ref<api.Clash>.bytes(): rust2.std.Bytes
@kotlin.jvm.JvmName("Clash_reading") fun Ref<api.Clash>.reading(kotlin: kotlin.UInt): api.Reading
@kotlin.jvm.JvmName("Clash_joined") fun Ref<api.Clash>.joined(lent: rust2.std.Arg<rust2.std.Bytes>, owned: rust2.std.Bytes, maybe: rust2.std.Bytes?): rust2.std.Bytes
@kotlin.jvm.JvmName("Clash_tagged") suspend fun Ref<api.Clash>.tagged(tag: Ref<Str>): rust2.std.Str
@kotlin.jvm.JvmName("Clash_stamp-kotlin") fun Ref<api.Clash>.stamp(kotlin: kotlin.ULong): api.Stamp
@kotlin.jvm.JvmName("Clash_moment") fun Ref<api.Clash>.moment(kotlin: kotlin.ULong): api.Moment
@kotlin.jvm.JvmName("Clash_describe") fun Ref<api.Clash>.describe(text: rust2.std.Arg<rust2.std.Str>, n: kotlin.UInt, shape: api.Shape, out: RefMut<kotlin.UInt>): rust2.std.Str
@kotlin.jvm.JvmName("copy_Walk") fun Ref<api.Walk>.copy(): api.Walk
fun api.Walk.asMut(): RefMut<api.Walk>
@kotlin.jvm.JvmName("Walk_step") fun RefMut<api.Walk>.step(n: kotlin.UInt, last: rust2.std.Arg<rust2.std.Str>): kotlin.UInt
@kotlin.jvm.JvmName("Walk_feed") fun RefMut<api.Walk>.feed(text: Ref<Str>): BorrowedStr
@kotlin.jvm.JvmName("copy_Peer") fun Ref<api.Peer>.copy(): api.Peer
fun api.Peer.asRef(): Ref<api.Peer>
@kotlin.jvm.JvmName("Peer_aliases") fun Ref<api.Peer>.aliases(): kotlin.collections.List<rust2.std.Str>
@kotlin.jvm.JvmName("Peer_next") fun Ref<api.Peer>.next(name: rust2.std.Arg<rust2.std.Str>): api.Peer
@kotlin.jvm.JvmName("copy_Packet") fun Ref<api.Packet>.copy(): api.Packet
fun api.Packet.asMut(): RefMut<api.Packet>
@kotlin.jvm.JvmName("Packet_advance") fun RefMut<api.Packet>.advance()
@kotlin.jvm.JvmName("copy_Extent") fun Ref<api.Extent>.copy(): api.Extent
fun api.Extent.asMut(): RefMut<api.Extent>
@kotlin.jvm.JvmName("Extent_startSet") fun RefMut<api.Extent>.startSet(value: kotlin.ULong)
@kotlin.jvm.JvmName("Extent_slide") fun RefMut<api.Extent>.slide(by: kotlin.ULong): kotlin.ULong
@kotlin.jvm.JvmName("copy_Regs") fun Ref<api.Regs>.copy(): api.Regs
fun api.Regs.asMut(): RefMut<api.Regs>
@kotlin.jvm.JvmName("Regs_fcwSet") fun RefMut<api.Regs>.fcwSet(value: kotlin.UShort)
@kotlin.jvm.JvmName("Regs_wideSet") fun RefMut<api.Regs>.wideSet(value: kotlin.ULong)
@kotlin.jvm.JvmName("Regs_atSet") fun RefMut<api.Regs>.atSet(value: api.Point)
@kotlin.jvm.JvmName("Regs_tagSet") fun RefMut<api.Regs>.tagSet(value: kotlin.UByte)
@kotlin.jvm.JvmName("copy_Hits") fun Ref<api.Hits>.copy(): api.Hits
fun api.Hits.asMut(): RefMut<api.Hits>
@kotlin.jvm.JvmName("Hits_hitsSet") fun RefMut<api.Hits>.hitsSet(value: kotlin.ULong)
@kotlin.jvm.JvmName("Hits_missesSet") fun RefMut<api.Hits>.missesSet(value: kotlin.ULong)
@kotlin.jvm.JvmName("Hits_add") fun RefMut<api.Hits>.add(other: api.Hits)
@kotlin.jvm.JvmName("Hits_eq") fun RefMut<api.Hits>.eq(other: api.Hits): kotlin.Boolean
@kotlin.jvm.JvmName("copy_Score-kotlin") fun Ref<api.Score>.copy(): api.Score
@kotlin.jvm.JvmName("asMut_Score-kotlin") fun api.Score.asMut(): RefMut<api.Score>
@kotlin.jvm.JvmName("Score_add-kotlin") fun RefMut<api.Score>.add(other: api.Score)
@kotlin.jvm.JvmName("Score_take") fun RefMut<api.Score>.take(): kotlin.ULong
@kotlin.jvm.JvmName("Score_note") fun RefMut<api.Score>.note(mark: api.Mark): kotlin.ULong
@kotlin.jvm.JvmName("Score_absorb") fun RefMut<api.Score>.absorb(other: RefMut<api.Score>): kotlin.Pair<kotlin.ULong, kotlin.ULong>
@kotlin.jvm.JvmName("copy_Seat") fun Ref<api.Seat>.copy(): api.Seat
fun api.Seat.intoRef(): Ref<api.Seat>
@kotlin.jvm.JvmName("Seat_count") fun Ref<api.Seat>.count(): kotlin.ULong
@kotlin.jvm.JvmName("copy_Window") fun Ref<api.Window>.copy(): api.Window
fun api.Window.asRef(): Ref<api.Window>
@kotlin.jvm.JvmName("Window_contains") fun Ref<api.Window>.contains(n: kotlin.ULong): kotlin.Boolean
@kotlin.jvm.JvmName("copy_Reading") fun Ref<api.Reading>.copy(): api.Reading
fun api.Reading.asRef(): Ref<api.Reading>
@kotlin.jvm.JvmName("Reading_next") fun Ref<api.Reading>.next(): api.Reading?
@kotlin.jvm.JvmName("copy_Label") fun Ref<api.Label>.copy(): api.Label
fun api.Label.asRef(): Ref<api.Label>
fun api.Label.asMut(): RefMut<api.Label>
@kotlin.jvm.JvmName("Label_words") @kotlin.jvm.Throws(BorrowedStringException::class) fun Ref<api.Label>.words(): kotlin.Pair<BorrowedStr, BorrowedStr?>
fun api.Stamped.asRef(): Ref<api.Stamped>
@kotlin.jvm.JvmName("Stamped_total") fun Ref<api.Stamped>.total(): kotlin.ULong
fun api.Weighted.asRef(): Ref<api.Weighted>
@kotlin.jvm.JvmName("Weighted_total") fun Ref<api.Weighted>.total(): kotlin.ULong
fun loadApiPathKeys()
interface StartSeekable {
	fun seekStart(offset: ULong): ULong
	interface Java {
		@kotlin.jvm.Throws(java.io.IOException::class) fun seekStart(offset: Long): Long
	}
}

// rust2/std/FastNative.kt
package dalvik.annotation.optimization
@Retention(AnnotationRetention.BINARY) @Target(AnnotationTarget.FUNCTION) annotation class FastNative

// rust2/std/handle.kt
@RuntimeApi class __Handle(owner: Any, @kotlin.jvm.JvmField val raw: Long, private val free: __Drop?, private val type: String, private val drop: __Checked? = null, @kotlin.jvm.JvmField internal val roots: kotlin.Array<__Handle>? = null) {
	fun hold(): Int
	fun release(slot: Int)
	fun close(owner: Any)
	fun end()
	fun abandon()
	inline fun <R> hold(block: (Long) -> R): R
}
@RuntimeApi object __Keep {
	@kotlin.jvm.JvmField val REFERENCE = try { java.lang.ref.Reference::class.java.getMethod("reachabilityFence", Any::class.java) true } catch (e: NoSuchMethodException) { false }
	fun fence(o: Any?)
}
@RuntimeApi fun interface __Drop {
	fun drop(raw: Long)
}
@RuntimeApi interface __Checked {
	fun close(raw: Long, closing: __Handle?)
	fun drain(raw: Long): Boolean
}

// rust2/std/refs.kt
@RuntimeApi interface __Library {
	fun __copy(ptr: Long, len: Long, node: Long, epoch: Long): ByteArray
}
open class Ref<T> @RuntimeApi constructor(private val __library: __Library, ptr: Long, @RuntimeApi @get:kotlin.jvm.JvmSynthetic val __len: Long, @RuntimeApi @get:kotlin.jvm.JvmSynthetic val __node: Long, @RuntimeApi @get:kotlin.jvm.JvmSynthetic val __epoch: Long, private val __lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(), kind: String? = null, free: __Drop? = null) : AutoCloseable, Arg<T> {
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val __borrow: __Handle
	final override fun close()
	@RuntimeApi @kotlin.jvm.JvmSynthetic fun __of(library: __Library, kind: String): __Handle
}
open class RefMut<T> @RuntimeApi constructor(library: __Library, ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(), kind: String? = null, free: __Drop? = null) : Ref<T>(library, ptr, len, node, epoch, lenders, kind, free)
class BorrowedStr @RuntimeApi constructor(library: __Library, ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(), free: __Drop? = null) : Ref<Str>(library, ptr, len, node, epoch, lenders, "str", free) {
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
	fun copy(): Str
}
class BorrowedStrMut @RuntimeApi constructor(library: __Library, ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Str>(library, ptr, len, node, epoch, lenders, "str") {
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
	fun copy(): Str
}
class BorrowedBytes @RuntimeApi constructor(library: __Library, ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(), free: __Drop? = null) : Ref<Bytes>(library, ptr, len, node, epoch, lenders, "[u8]", free) {
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	fun toByteArray(): ByteArray
	fun copy(): Bytes
}
class BorrowedBytesMut @RuntimeApi constructor(library: __Library, ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : RefMut<Bytes>(library, ptr, len, node, epoch, lenders, "[u8]") {
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	fun toByteArray(): ByteArray
	fun copy(): Bytes
}

// rust2/std/std.kt
@kotlin.jvm.JvmField val ABI: Int
@kotlin.RequiresOptIn("only rust2's generated bindings use this, which changes with rust2-std's ABI", kotlin.RequiresOptIn.Level.ERROR) @kotlin.annotation.Retention(kotlin.annotation.AnnotationRetention.BINARY) @kotlin.annotation.Target(kotlin.annotation.AnnotationTarget.CLASS, kotlin.annotation.AnnotationTarget.CONSTRUCTOR, kotlin.annotation.AnnotationTarget.FUNCTION, kotlin.annotation.AnnotationTarget.PROPERTY)
annotation class RuntimeApi
fun interface Waker {
	fun wake()
}
class Mut<T>(var value: T)
interface Arg<out T> {
	companion object {
		@kotlin.jvm.JvmStatic fun <T> of(value: T): Arg<T>
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("ofUnsigned") fun of(value: UShortArray): Arg<UShortArray>
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("ofUnsigned") fun of(value: UIntArray): Arg<UIntArray>
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("ofUnsigned") fun of(value: ULongArray): Arg<ULongArray>
	}
}
@RuntimeApi @kotlin.jvm.JvmSynthetic @kotlin.Suppress("UNCHECKED_CAST") fun <T> viewed(arg: Arg<T>): T
class Bytes private constructor(private val array: ByteArray?, private val direct: java.nio.ByteBuffer?, private val lent: Lent?, private val offset: Int, val size: Int) : Arg<Bytes> {
	constructor(bytes: ByteArray)
	constructor(buffer: java.nio.ByteBuffer)
	operator fun get(index: Int): Byte
	fun slice(startIndex: Int, endIndex: Int = size): Bytes
	fun copyInto(destination: ByteArray, destinationOffset: Int = 0, startIndex: Int = 0, endIndex: Int = size): ByteArray
	fun copyInto(destination: java.nio.ByteBuffer, startIndex: Int = 0, endIndex: Int = size): java.nio.ByteBuffer
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val held: Any?
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val owner: Long
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val start: Int
	fun toByteArray(): ByteArray
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	companion object {
		@RuntimeApi const val DIRECT: Long
		@RuntimeApi @kotlin.jvm.JvmSynthetic fun lent(owner: Long, lender: Long, size: Int): Bytes
		@RuntimeApi @kotlin.jvm.JvmSynthetic fun natives(): java.lang.Class<*>
		@RuntimeApi @kotlin.jvm.JvmSynthetic fun registered()
	}
}

// rust2/std/types.kt
object Unsigned {
	@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("box") fun box(bits: Byte): UByte?
	@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("box") fun box(bits: Short): UShort?
	@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("box") fun box(bits: Int): UInt?
	@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("box") fun box(bits: Long): ULong?
	@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("bits") fun bits(value: UByte?): Byte
	@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("bits") fun bits(value: UShort?): Short
	@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("bits") fun bits(value: UInt?): Int
	@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("bits") fun bits(value: ULong?): Long
}
class Duration(@get:kotlin.jvm.JvmName("getSecs") val secs: ULong, @get:kotlin.jvm.JvmName("getNanos") val nanos: UInt = 0u) : kotlin.Comparable<Duration> {
	constructor(duration: kotlin.time.Duration)
	fun toKotlinDuration(): kotlin.time.Duration
	override fun compareTo(other: Duration): Int
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
	companion object {
		val ZERO = Duration(0u)
		val MAX = Duration(ULong.MAX_VALUE, NANOS - 1u)
	}
}
sealed class Option<out T> {
	data class Some<out T>(val value: T) : Option<T>()
	data object None : Option<kotlin.Nothing>()
	fun getOrNull(): T?
	companion object {
		@kotlin.jvm.JvmStatic fun <T : Any> of(value: T?): Option<T>
	}
}
sealed class Result<out T, out E> {
	data class Ok<out T>(val value: T) : Result<T, kotlin.Nothing>()
	data class Err<out E>(val error: E) : Result<kotlin.Nothing, E>()
}
class UnitException : Exception() {
	val error: kotlin.Unit
	override val message: String
}
sealed interface IpAddr {
	fun toInetAddress(): java.net.InetAddress
	companion object {
		@kotlin.jvm.JvmStatic fun of(address: java.net.InetAddress): IpAddr
	}
}
@kotlin.jvm.JvmInline value class Ipv4Addr(val bits: UInt) : IpAddr {
	constructor(octets: ByteArray)
	constructor(a: UByte, b: UByte, c: UByte, d: UByte)
	fun octets(): ByteArray
	override fun toInetAddress(): java.net.InetAddress
	override fun toString(): String
}
class Ipv6Addr private constructor(@RuntimeApi @get:kotlin.jvm.JvmSynthetic val hi: Long, @RuntimeApi @get:kotlin.jvm.JvmSynthetic val lo: Long) : IpAddr {
	constructor(octets: ByteArray)
	constructor(address: java.net.Inet6Address)
	fun octets(): ByteArray
	override fun toInetAddress(): java.net.Inet6Address
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
	companion object {
		@RuntimeApi @kotlin.jvm.JvmSynthetic fun of(hi: Long, lo: Long): Ipv6Addr
	}
}
sealed interface SocketAddr {
	val port: UShort
	fun toInetSocketAddress(): java.net.InetSocketAddress
	companion object {
		@kotlin.jvm.JvmStatic fun of(address: java.net.InetSocketAddress): SocketAddr
	}
}
@kotlin.jvm.JvmInline value class SocketAddrV4 private constructor(private val bits: Long) : SocketAddr {
	constructor(ip: Ipv4Addr, port: UShort)
	constructor(address: java.net.InetSocketAddress)
	val ip: Ipv4Addr
	override val port: UShort
	override fun toInetSocketAddress(): java.net.InetSocketAddress
	override fun toString(): String
}
class SocketAddrV6(val ip: Ipv6Addr, override val port: UShort, @get:kotlin.jvm.JvmName("getFlowinfo") val flowinfo: UInt = 0u, @get:kotlin.jvm.JvmName("getScopeId") val scopeId: UInt = 0u) : SocketAddr {
	constructor(address: java.net.InetSocketAddress)
	override fun toInetSocketAddress(): java.net.InetSocketAddress
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
}
class PathBuf private constructor(bytes: ByteArray, given: Boolean) {
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val bytes: ByteArray
	constructor(bytes: ByteArray)
	constructor(path: String)
	fun toByteArray(): ByteArray
	fun toText(): String
	fun toPath(): java.nio.file.Path
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
	companion object {
		@RuntimeApi @kotlin.jvm.JvmSynthetic fun of(bytes: ByteArray): PathBuf
	}
}
class Str private constructor(bytes: ByteArray, given: Boolean) : kotlin.Comparable<Str>, Arg<Str> {
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val bytes: ByteArray
	constructor(text: String)
	constructor(utf8: ByteArray)
	val size: Int
	fun toByteArray(): ByteArray
	override fun toString(): String
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun compareTo(other: Str): Int
	companion object {
		@RuntimeApi @kotlin.jvm.JvmSynthetic fun of(bytes: ByteArray): Str
	}
}
class StaticStr(text: Str) {
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val bytes: ByteArray
	constructor(text: String)
}
class StaticBytes(bytes: ByteArray) {
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val bytes: ByteArray
}
@kotlin.jvm.JvmInline value class Scalar(val value: Int) : kotlin.Comparable<Scalar> {
	constructor(char: Char)
	override fun compareTo(other: Scalar): Int
	override fun toString(): String
}
@kotlin.jvm.JvmInline value class USize(val value: ULong) : kotlin.Comparable<USize> {
	override fun compareTo(other: USize): Int
	override fun toString(): String
	companion object {
		val MIN: USize
		val MAX: USize
	}
}
@kotlin.jvm.JvmInline value class ISize(val value: Long) : kotlin.Comparable<ISize> {
	override fun compareTo(other: ISize): Int
	override fun toString(): String
	companion object {
		val MIN: ISize
		val MAX: ISize
	}
}
class U128(val value: java.math.BigInteger) : kotlin.Comparable<U128> {
	constructor(value: ULong)
	override fun compareTo(other: U128): Int
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
	companion object {
		@kotlin.jvm.JvmField val MIN: U128
		@kotlin.jvm.JvmField val MAX: U128
		@RuntimeApi @kotlin.jvm.JvmSynthetic fun of(lo: Long, hi: Long): U128
	}
}
class I128(val value: java.math.BigInteger) : kotlin.Comparable<I128> {
	constructor(value: Long)
	override fun compareTo(other: I128): Int
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
	companion object {
		@kotlin.jvm.JvmField val MIN: I128
		@kotlin.jvm.JvmField val MAX: I128
		@RuntimeApi @kotlin.jvm.JvmSynthetic fun of(lo: Long, hi: Long): I128
	}
}
@kotlin.jvm.JvmInline value class NonZeroU8(val value: UByte) : kotlin.Comparable<NonZeroU8> {
	override fun compareTo(other: NonZeroU8): Int
	override fun toString(): String
}
@kotlin.jvm.JvmInline value class NonZeroU16(val value: UShort) : kotlin.Comparable<NonZeroU16> {
	override fun compareTo(other: NonZeroU16): Int
	override fun toString(): String
}
@kotlin.jvm.JvmInline value class NonZeroU32(val value: UInt) : kotlin.Comparable<NonZeroU32> {
	override fun compareTo(other: NonZeroU32): Int
	override fun toString(): String
}
@kotlin.jvm.JvmInline value class NonZeroU64(val value: ULong) : kotlin.Comparable<NonZeroU64> {
	override fun compareTo(other: NonZeroU64): Int
	override fun toString(): String
}
@kotlin.jvm.JvmInline value class NonZeroUSize(val value: USize) : kotlin.Comparable<NonZeroUSize> {
	override fun compareTo(other: NonZeroUSize): Int
	override fun toString(): String
}
class NonZeroU128(val value: U128) : kotlin.Comparable<NonZeroU128> {
	override fun compareTo(other: NonZeroU128): Int
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
}
@kotlin.jvm.JvmInline value class NonZeroI8(val value: Byte) : kotlin.Comparable<NonZeroI8> {
	override fun compareTo(other: NonZeroI8): Int
	override fun toString(): String
}
@kotlin.jvm.JvmInline value class NonZeroI16(val value: Short) : kotlin.Comparable<NonZeroI16> {
	override fun compareTo(other: NonZeroI16): Int
	override fun toString(): String
}
@kotlin.jvm.JvmInline value class NonZeroI32(val value: Int) : kotlin.Comparable<NonZeroI32> {
	override fun compareTo(other: NonZeroI32): Int
	override fun toString(): String
}
@kotlin.jvm.JvmInline value class NonZeroI64(val value: Long) : kotlin.Comparable<NonZeroI64> {
	override fun compareTo(other: NonZeroI64): Int
	override fun toString(): String
}
@kotlin.jvm.JvmInline value class NonZeroISize(val value: ISize) : kotlin.Comparable<NonZeroISize> {
	override fun compareTo(other: NonZeroISize): Int
	override fun toString(): String
}
class NonZeroI128(val value: I128) : kotlin.Comparable<NonZeroI128> {
	override fun compareTo(other: NonZeroI128): Int
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
}
class InvalidValueException(message: String) : kotlin.IllegalArgumentException(message)
@RuntimeApi object Eq {
	fun same(a: Any?, b: Any?): Boolean
	fun hashOf(vararg fields: Any?): Int
	fun hash(a: Any?): Int
	fun keySnapshot(value: Any?): KeySnapshot
	fun keyClone(raw: Any?): Any?
	fun composite(tag: Class<*>, fields: List<Any?>, rebuild: (List<Any?>) -> Any?): KeySnapshot
	fun sameKey(a: Any?, b: Any?): Boolean
	fun hashKey(a: Any?): Int
	fun member(value: Any?): Boolean
}
@RuntimeApi interface HandleBearing {
	val __hasHandle: Boolean
}
@RuntimeApi interface Keyable {
	fun __keySnapshot(): KeySnapshot
	fun __keyClone(): Any?
}
@RuntimeApi class KeySnapshot(val raw: Any?, val eqKey: Any? = raw, val hasHandle: Boolean = false) {
	@Suppress("UNCHECKED_CAST") fun <T> custom(tag: Class<T>, eq: (T, T) -> Boolean, hash: (T) -> Int): KeySnapshot
}
class Key<T>(value: T) : HandleBearing {
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic @Suppress("UNCHECKED_CAST") val raw: T
	@RuntimeApi override val __hasHandle: Boolean
	@Suppress("UNCHECKED_CAST") fun clone(): T
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
}
class PathKey(val path: PathBuf) {
	constructor(path: String)
	constructor(path: ByteArray)
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
}
class BTreeSetKey<T>(items: Iterable<T>) : Iterable<T>, HandleBearing {
	@RuntimeApi override val __hasHandle: Boolean
	val size: Int
	operator fun contains(item: T): Boolean
	override fun iterator(): Iterator<T>
	fun toList(): List<T>
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
}
class BTreeMapKey<K, V>(items: Iterable<Pair<K, V>>) : HandleBearing {
	@RuntimeApi override val __hasHandle: Boolean
	val size: Int
	fun containsKey(key: K): Boolean
	operator fun get(key: K): V?
	val entries: Set<Map.Entry<K, V>>
	fun toList(): List<Pair<K, V>>
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
}
