// moq.kt
abstract class Ref<T> internal constructor(ptr: Long, internal val __len: Long, internal val __node: Long, internal val __epoch: Long) : AutoCloseable {
	final override fun close()
}
abstract class RefMut<T> internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<T>(ptr, len, node, epoch)
class BorrowedStr internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<Str>(ptr, len, node, epoch) {
	override fun toString(): String
	fun copy(): Str
}
class BorrowedBytes internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<Bytes>(ptr, len, node, epoch) {
	fun toByteArray(): ByteArray
	fun copy(): Bytes
}
enum class Bound {
	UNBOUNDED,
	INCLUDED,
	EXCLUDED,
}
data class BoundU64(val kind: Bound, @get:kotlin.jvm.JvmName("getValue") val value: kotlin.ULong) {
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {}
}
data class BoundsU64(val start: BoundU64, val end: BoundU64)
data class RangeU64(@get:kotlin.jvm.JvmName("getStart") val start: kotlin.ULong, @get:kotlin.jvm.JvmName("getEnd") val end: kotlin.ULong) {
	companion object {}
}
class ArrayU8x16(bytes: ByteArray) {
	operator fun get(index: Int): Byte
	fun toByteArray(): ByteArray
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
}
class ArrayU8x2(bytes: ByteArray) {
	operator fun get(index: Int): Byte
	fun toByteArray(): ByteArray
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
}
class ArrayU8x32(bytes: ByteArray) {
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
class ArrayU8x6(bytes: ByteArray) {
	operator fun get(index: Int): Byte
	fun toByteArray(): ByteArray
	override fun equals(other: Any?): Boolean
	override fun hashCode(): Int
	override fun toString(): String
}
@kotlin.jvm.JvmInline value class TimeOverflow internal constructor(internal val bits: Long) {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
@kotlin.jvm.JvmInline value class Timescale internal constructor(internal val bits: Long) : kotlin.Comparable<Timescale> {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun partialCompareTo(other: moq.Timescale): kotlin.Int?
	override fun compareTo(other: moq.Timescale): kotlin.Int
	fun asU64(): kotlin.ULong
	companion object {
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getSECOND-kotlin") val SECOND: moq.Timescale
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getMILLI-kotlin") val MILLI: moq.Timescale
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getMICRO-kotlin") val MICRO: moq.Timescale
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getNANO-kotlin") val NANO: moq.Timescale
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") @kotlin.jvm.Throws(TimeOverflowException::class) fun new(unitsPerSecond: kotlin.ULong): moq.Timescale
	}
}
class Timestamp internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.Timestamp): kotlin.Int?
	@kotlin.jvm.JvmName("value") fun value(): kotlin.ULong
	@kotlin.jvm.JvmName("scale") fun scale(): moq.Timescale?
	fun isZero(): kotlin.Boolean
	@kotlin.jvm.JvmName("convert-kotlin") @kotlin.jvm.Throws(TimeOverflowException::class) fun convert(newScale: moq.Timescale): moq.Timestamp
	@kotlin.jvm.JvmName("asScale-kotlin") @kotlin.jvm.Throws(TimeOverflowException::class) fun asScale(target: moq.Timescale): rust2.std.U128
	@kotlin.jvm.JvmName("asSecs") @kotlin.jvm.Throws(TimeOverflowException::class) fun asSecs(): kotlin.ULong
	@kotlin.jvm.Throws(TimeOverflowException::class) fun asMillis(): rust2.std.U128
	@kotlin.jvm.Throws(TimeOverflowException::class) fun asMicros(): rust2.std.U128
	@kotlin.jvm.Throws(TimeOverflowException::class) fun asNanos(): rust2.std.U128
	@kotlin.jvm.Throws(TimeOverflowException::class) fun checkedAdd(rhs: moq.Timestamp): moq.Timestamp
	@kotlin.jvm.Throws(TimeOverflowException::class) fun checkedSub(rhs: moq.Timestamp): moq.Timestamp
	companion object {
		@kotlin.jvm.JvmStatic val ZERO: moq.Timestamp
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") @kotlin.jvm.Throws(TimeOverflowException::class) fun new(value: kotlin.ULong, scale: moq.Timescale): moq.Timestamp
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("unscaled") fun unscaled(key: kotlin.ULong): moq.Timestamp
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromScale") @kotlin.jvm.Throws(TimeOverflowException::class) fun fromScale(value: kotlin.ULong, unitsPerSecond: kotlin.ULong): moq.Timestamp
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromSecs") @kotlin.jvm.Throws(TimeOverflowException::class) fun fromSecs(seconds: kotlin.ULong): moq.Timestamp
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromMillis") @kotlin.jvm.Throws(TimeOverflowException::class) fun fromMillis(millis: kotlin.ULong): moq.Timestamp
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromMicros") @kotlin.jvm.Throws(TimeOverflowException::class) fun fromMicros(micros: kotlin.ULong): moq.Timestamp
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromNanos") @kotlin.jvm.Throws(TimeOverflowException::class) fun fromNanos(nanos: kotlin.ULong): moq.Timestamp
	}
}
@kotlin.jvm.JvmInline value class ClockInstant internal constructor(internal val bits: Long) : kotlin.Comparable<ClockInstant> {
	fun debug(): kotlin.String
	fun partialCompareTo(other: moq.ClockInstant): kotlin.Int?
	override fun compareTo(other: moq.ClockInstant): kotlin.Int
	fun elapsed(): rust2.std.Duration
	fun durationSince(earlier: moq.ClockInstant): rust2.std.Duration
	fun checkedDurationSince(earlier: moq.ClockInstant): rust2.std.Duration?
	fun saturatingDurationSince(earlier: moq.ClockInstant): rust2.std.Duration
	fun checkedAdd(duration: rust2.std.Duration): moq.ClockInstant?
	fun checkedSub(duration: rust2.std.Duration): moq.ClockInstant?
	fun saturatingAdd(duration: rust2.std.Duration): moq.ClockInstant
	fun saturatingSub(duration: rust2.std.Duration): moq.ClockInstant
	fun intoStd(): moq.Instant
	companion object {
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getZERO-kotlin") val ZERO: moq.ClockInstant
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("now-kotlin") fun now(): moq.ClockInstant
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromStd-kotlin") fun fromStd(at: moq.Instant): moq.ClockInstant
	}
}
@kotlin.jvm.JvmInline value class ClockElapsed internal constructor(internal val bits: Long) {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
@kotlin.jvm.JvmInline value class ClockWall internal constructor(internal val bits: Long) : kotlin.Comparable<ClockWall> {
	fun debug(): kotlin.String
	fun partialCompareTo(other: moq.ClockWall): kotlin.Int?
	override fun compareTo(other: moq.ClockWall): kotlin.Int
	fun checkedDurationSince(earlier: moq.ClockWall): rust2.std.Duration?
	fun saturatingDurationSince(earlier: moq.ClockWall): rust2.std.Duration
	fun checkedAdd(duration: rust2.std.Duration): moq.ClockWall?
	fun saturatingAdd(duration: rust2.std.Duration): moq.ClockWall
	fun checkedSub(duration: rust2.std.Duration): moq.ClockWall?
	companion object {
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getUNIXEPOCH-kotlin") val UNIXEPOCH: moq.ClockWall
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromUnixSecs-kotlin") fun fromUnixSecs(secs: kotlin.ULong): moq.ClockWall
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("now-kotlin") fun now(): moq.ClockWall
	}
}
data class SetupToken(@get:kotlin.jvm.JvmName("getKind") val kind: kotlin.ULong, val value: rust2.std.Bytes) {
	fun debug(): kotlin.String
	companion object {}
}
class StatsContent internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getBytesGet") val bytesGet: kotlin.ULong
	@kotlin.jvm.JvmName("bytesSet") fun bytesSet(value: kotlin.ULong): moq.StatsContent
	@get:kotlin.jvm.JvmName("getFramesGet") val framesGet: kotlin.ULong
	@kotlin.jvm.JvmName("framesSet") fun framesSet(value: kotlin.ULong): moq.StatsContent
	@get:kotlin.jvm.JvmName("getGroupsGet") val groupsGet: kotlin.ULong
	@kotlin.jvm.JvmName("groupsSet") fun groupsSet(value: kotlin.ULong): moq.StatsContent
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsContent
	}
}
class StatsTraffic internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getAnnouncesStartedGet") val announcesStartedGet: kotlin.ULong
	@kotlin.jvm.JvmName("announcesStartedSet") fun announcesStartedSet(value: kotlin.ULong): moq.StatsTraffic
	@get:kotlin.jvm.JvmName("getAnnouncesEndedGet") val announcesEndedGet: kotlin.ULong
	@kotlin.jvm.JvmName("announcesEndedSet") fun announcesEndedSet(value: kotlin.ULong): moq.StatsTraffic
	@get:kotlin.jvm.JvmName("getAnnouncedBytesGet") val announcedBytesGet: kotlin.ULong
	@kotlin.jvm.JvmName("announcedBytesSet") fun announcedBytesSet(value: kotlin.ULong): moq.StatsTraffic
	@get:kotlin.jvm.JvmName("getBroadcastsStartedGet") val broadcastsStartedGet: kotlin.ULong
	@kotlin.jvm.JvmName("broadcastsStartedSet") fun broadcastsStartedSet(value: kotlin.ULong): moq.StatsTraffic
	@get:kotlin.jvm.JvmName("getBroadcastsEndedGet") val broadcastsEndedGet: kotlin.ULong
	@kotlin.jvm.JvmName("broadcastsEndedSet") fun broadcastsEndedSet(value: kotlin.ULong): moq.StatsTraffic
	@get:kotlin.jvm.JvmName("getSubscriptionsStartedGet") val subscriptionsStartedGet: kotlin.ULong
	@kotlin.jvm.JvmName("subscriptionsStartedSet") fun subscriptionsStartedSet(value: kotlin.ULong): moq.StatsTraffic
	@get:kotlin.jvm.JvmName("getSubscriptionsEndedGet") val subscriptionsEndedGet: kotlin.ULong
	@kotlin.jvm.JvmName("subscriptionsEndedSet") fun subscriptionsEndedSet(value: kotlin.ULong): moq.StatsTraffic
	@get:kotlin.jvm.JvmName("getFetchesGet") val fetchesGet: kotlin.ULong
	@kotlin.jvm.JvmName("fetchesSet") fun fetchesSet(value: kotlin.ULong): moq.StatsTraffic
	@get:kotlin.jvm.JvmName("getBytesGet") val bytesGet: kotlin.ULong
	@kotlin.jvm.JvmName("bytesSet") fun bytesSet(value: kotlin.ULong): moq.StatsTraffic
	@get:kotlin.jvm.JvmName("getFramesGet") val framesGet: kotlin.ULong
	@kotlin.jvm.JvmName("framesSet") fun framesSet(value: kotlin.ULong): moq.StatsTraffic
	@get:kotlin.jvm.JvmName("getGroupsGet") val groupsGet: kotlin.ULong
	@kotlin.jvm.JvmName("groupsSet") fun groupsSet(value: kotlin.ULong): moq.StatsTraffic
	@get:kotlin.jvm.JvmName("getDatagramsGet") val datagramsGet: kotlin.ULong
	@kotlin.jvm.JvmName("datagramsSet") fun datagramsSet(value: kotlin.ULong): moq.StatsTraffic
	@get:kotlin.jvm.JvmName("getInflatedGet") val inflatedGet: kotlin.ULong
	@kotlin.jvm.JvmName("inflatedSet") fun inflatedSet(value: kotlin.ULong): moq.StatsTraffic
	val staleGet: moq.StatsContent
	fun staleSet(value: moq.StatsContent): moq.StatsTraffic
	fun add(other: moq.StatsTraffic): moq.StatsTraffic
	@kotlin.jvm.JvmName("activeBroadcasts") fun activeBroadcasts(): kotlin.ULong
	@kotlin.jvm.JvmName("activeSubscriptions") fun activeSubscriptions(): kotlin.ULong
	fun isIdle(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsTraffic
	}
}
class StatsPresence internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val sessionsRefusedGet: moq.StatsRefusals
	fun sessionsRefusedSet(value: moq.StatsRefusals): moq.StatsPresence
	val sessionsFailedGet: moq.StatsFailures
	fun sessionsFailedSet(value: moq.StatsFailures): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getRequestsGet") val requestsGet: kotlin.ULong
	@kotlin.jvm.JvmName("requestsSet") fun requestsSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getSessionsStartedGet") val sessionsStartedGet: kotlin.ULong
	@kotlin.jvm.JvmName("sessionsStartedSet") fun sessionsStartedSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getSessionsEndedGet") val sessionsEndedGet: kotlin.ULong
	@kotlin.jvm.JvmName("sessionsEndedSet") fun sessionsEndedSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getSentBytesGet") val sentBytesGet: kotlin.ULong
	@kotlin.jvm.JvmName("sentBytesSet") fun sentBytesSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getReceivedBytesGet") val receivedBytesGet: kotlin.ULong
	@kotlin.jvm.JvmName("receivedBytesSet") fun receivedBytesSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getAnnouncesPeakGet") val announcesPeakGet: kotlin.ULong
	@kotlin.jvm.JvmName("announcesPeakSet") fun announcesPeakSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getSubscriptionsPeakGet") val subscriptionsPeakGet: kotlin.ULong
	@kotlin.jvm.JvmName("subscriptionsPeakSet") fun subscriptionsPeakSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getWireTxGet") val wireTxGet: kotlin.ULong
	@kotlin.jvm.JvmName("wireTxSet") fun wireTxSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getWireRxGet") val wireRxGet: kotlin.ULong
	@kotlin.jvm.JvmName("wireRxSet") fun wireRxSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getWireLostGet") val wireLostGet: kotlin.ULong
	@kotlin.jvm.JvmName("wireLostSet") fun wireLostSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getCreditStallsGet") val creditStallsGet: kotlin.ULong
	@kotlin.jvm.JvmName("creditStallsSet") fun creditStallsSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getCreditStalledUsGet") val creditStalledUsGet: kotlin.ULong
	@kotlin.jvm.JvmName("creditStalledUsSet") fun creditStalledUsSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getCreditHeldReadersUsGet") val creditHeldReadersUsGet: kotlin.ULong
	@kotlin.jvm.JvmName("creditHeldReadersUsSet") fun creditHeldReadersUsSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getCreditHeldEvictedUsGet") val creditHeldEvictedUsGet: kotlin.ULong
	@kotlin.jvm.JvmName("creditHeldEvictedUsSet") fun creditHeldEvictedUsSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getCwndBlockedUsGet") val cwndBlockedUsGet: kotlin.ULong
	@kotlin.jvm.JvmName("cwndBlockedUsSet") fun cwndBlockedUsSet(value: kotlin.ULong): moq.StatsPresence
	@get:kotlin.jvm.JvmName("getPacingBlockedUsGet") val pacingBlockedUsGet: kotlin.ULong
	@kotlin.jvm.JvmName("pacingBlockedUsSet") fun pacingBlockedUsSet(value: kotlin.ULong): moq.StatsPresence
	val routesGet: moq.StatsRoutes
	fun routesSet(value: moq.StatsRoutes): moq.StatsPresence
	fun rebaseWire(start: moq.StatsPresence): moq.StatsPresence
	fun add(other: moq.StatsPresence): moq.StatsPresence
	@kotlin.jvm.JvmName("active") fun active(): kotlin.ULong
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsPresence
	}
}
class StatsActivity internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getIdleGet") val idleGet: kotlin.ULong
	@kotlin.jvm.JvmName("idleSet") fun idleSet(value: kotlin.ULong): moq.StatsActivity
	@get:kotlin.jvm.JvmName("getActiveGet") val activeGet: kotlin.ULong
	@kotlin.jvm.JvmName("activeSet") fun activeSet(value: kotlin.ULong): moq.StatsActivity
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsActivity
	}
}
class StatsTotals internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getTxGet") val txGet: kotlin.ULong
	@kotlin.jvm.JvmName("txSet") fun txSet(value: kotlin.ULong): moq.StatsTotals
	@get:kotlin.jvm.JvmName("getRxGet") val rxGet: kotlin.ULong
	@kotlin.jvm.JvmName("rxSet") fun rxSet(value: kotlin.ULong): moq.StatsTotals
	@get:kotlin.jvm.JvmName("getTxMessagesGet") val txMessagesGet: kotlin.ULong
	@kotlin.jvm.JvmName("txMessagesSet") fun txMessagesSet(value: kotlin.ULong): moq.StatsTotals
	@get:kotlin.jvm.JvmName("getRxMessagesGet") val rxMessagesGet: kotlin.ULong
	@kotlin.jvm.JvmName("rxMessagesSet") fun rxMessagesSet(value: kotlin.ULong): moq.StatsTotals
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsTotals
	}
}
class StatsFailures internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getIdleTimeoutGet") val idleTimeoutGet: kotlin.ULong
	@kotlin.jvm.JvmName("idleTimeoutSet") fun idleTimeoutSet(value: kotlin.ULong): moq.StatsFailures
	@get:kotlin.jvm.JvmName("getTransportGet") val transportGet: kotlin.ULong
	@kotlin.jvm.JvmName("transportSet") fun transportSet(value: kotlin.ULong): moq.StatsFailures
	@get:kotlin.jvm.JvmName("getApplicationGet") val applicationGet: kotlin.ULong
	@kotlin.jvm.JvmName("applicationSet") fun applicationSet(value: kotlin.ULong): moq.StatsFailures
	@get:kotlin.jvm.JvmName("getExpiredGet") val expiredGet: kotlin.ULong
	@kotlin.jvm.JvmName("expiredSet") fun expiredSet(value: kotlin.ULong): moq.StatsFailures
	@kotlin.jvm.JvmName("count") fun count(kind: moq.StatsFailure): kotlin.ULong
	fun add(other: moq.StatsFailures): moq.StatsFailures
	fun regressed(previous: moq.StatsFailures): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsFailures
	}
}
class StatsRefusals internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getRefusedGet") val refusedGet: kotlin.ULong
	@kotlin.jvm.JvmName("refusedSet") fun refusedSet(value: kotlin.ULong): moq.StatsRefusals
	@get:kotlin.jvm.JvmName("getUnavailableGet") val unavailableGet: kotlin.ULong
	@kotlin.jvm.JvmName("unavailableSet") fun unavailableSet(value: kotlin.ULong): moq.StatsRefusals
	@get:kotlin.jvm.JvmName("getRequestGet") val requestGet: kotlin.ULong
	@kotlin.jvm.JvmName("requestSet") fun requestSet(value: kotlin.ULong): moq.StatsRefusals
	@get:kotlin.jvm.JvmName("getForbiddenGet") val forbiddenGet: kotlin.ULong
	@kotlin.jvm.JvmName("forbiddenSet") fun forbiddenSet(value: kotlin.ULong): moq.StatsRefusals
	@get:kotlin.jvm.JvmName("getMembershipGet") val membershipGet: kotlin.ULong
	@kotlin.jvm.JvmName("membershipSet") fun membershipSet(value: kotlin.ULong): moq.StatsRefusals
	@get:kotlin.jvm.JvmName("getExpiredGet") val expiredGet: kotlin.ULong
	@kotlin.jvm.JvmName("expiredSet") fun expiredSet(value: kotlin.ULong): moq.StatsRefusals
	@kotlin.jvm.JvmName("count") fun count(kind: moq.StatsRefusalKind): kotlin.ULong
	fun add(other: moq.StatsRefusals): moq.StatsRefusals
	fun regressed(previous: moq.StatsRefusals): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsRefusals
	}
}
class StatsRouteCloses internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getStalledGet") val stalledGet: kotlin.ULong
	@kotlin.jvm.JvmName("stalledSet") fun stalledSet(value: kotlin.ULong): moq.StatsRouteCloses
	@get:kotlin.jvm.JvmName("getOverrunGet") val overrunGet: kotlin.ULong
	@kotlin.jvm.JvmName("overrunSet") fun overrunSet(value: kotlin.ULong): moq.StatsRouteCloses
	@get:kotlin.jvm.JvmName("getMalformedGet") val malformedGet: kotlin.ULong
	@kotlin.jvm.JvmName("malformedSet") fun malformedSet(value: kotlin.ULong): moq.StatsRouteCloses
	@get:kotlin.jvm.JvmName("getRoleGet") val roleGet: kotlin.ULong
	@kotlin.jvm.JvmName("roleSet") fun roleSet(value: kotlin.ULong): moq.StatsRouteCloses
	@get:kotlin.jvm.JvmName("getUnaskedGet") val unaskedGet: kotlin.ULong
	@kotlin.jvm.JvmName("unaskedSet") fun unaskedSet(value: kotlin.ULong): moq.StatsRouteCloses
	@get:kotlin.jvm.JvmName("getOtherGet") val otherGet: kotlin.ULong
	@kotlin.jvm.JvmName("otherSet") fun otherSet(value: kotlin.ULong): moq.StatsRouteCloses
	@kotlin.jvm.JvmName("count") fun count(kind: moq.StatsRouteClose): kotlin.ULong
	@kotlin.jvm.JvmName("total") fun total(): kotlin.ULong
	fun add(other: moq.StatsRouteCloses): moq.StatsRouteCloses
	fun regressed(previous: moq.StatsRouteCloses): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsRouteCloses
	}
}
class StatsRouteRefusals internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getPathGet") val pathGet: kotlin.ULong
	@kotlin.jvm.JvmName("pathSet") fun pathSet(value: kotlin.ULong): moq.StatsRouteRefusals
	@get:kotlin.jvm.JvmName("getScopeGet") val scopeGet: kotlin.ULong
	@kotlin.jvm.JvmName("scopeSet") fun scopeSet(value: kotlin.ULong): moq.StatsRouteRefusals
	@get:kotlin.jvm.JvmName("getLoopedGet") val loopedGet: kotlin.ULong
	@kotlin.jvm.JvmName("loopedSet") fun loopedSet(value: kotlin.ULong): moq.StatsRouteRefusals
	@kotlin.jvm.JvmName("count") fun count(kind: moq.StatsRouteRefusal): kotlin.ULong
	@kotlin.jvm.JvmName("total") fun total(): kotlin.ULong
	fun add(other: moq.StatsRouteRefusals): moq.StatsRouteRefusals
	fun regressed(previous: moq.StatsRouteRefusals): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsRouteRefusals
	}
}
class StatsRoutes internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getChangedGet") val changedGet: kotlin.ULong
	@kotlin.jvm.JvmName("changedSet") fun changedSet(value: kotlin.ULong): moq.StatsRoutes
	@get:kotlin.jvm.JvmName("getRewrittenGet") val rewrittenGet: kotlin.ULong
	@kotlin.jvm.JvmName("rewrittenSet") fun rewrittenSet(value: kotlin.ULong): moq.StatsRoutes
	val sentGet: moq.StatsWithdrawals
	fun sentSet(value: moq.StatsWithdrawals): moq.StatsRoutes
	val receivedGet: moq.StatsWithdrawals
	fun receivedSet(value: moq.StatsWithdrawals): moq.StatsRoutes
	val refusedGet: moq.StatsRouteRefusals
	fun refusedSet(value: moq.StatsRouteRefusals): moq.StatsRoutes
	val closedGet: moq.StatsRouteCloses
	fun closedSet(value: moq.StatsRouteCloses): moq.StatsRoutes
	fun add(other: moq.StatsRoutes): moq.StatsRoutes
	fun regressed(previous: moq.StatsRoutes): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsRoutes
	}
}
class StatsWithdrawals internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getDeadGet") val deadGet: kotlin.ULong
	@kotlin.jvm.JvmName("deadSet") fun deadSet(value: kotlin.ULong): moq.StatsWithdrawals
	@get:kotlin.jvm.JvmName("getDrainGet") val drainGet: kotlin.ULong
	@kotlin.jvm.JvmName("drainSet") fun drainSet(value: kotlin.ULong): moq.StatsWithdrawals
	@kotlin.jvm.JvmName("count") fun count(kind: moq.StatsWithdrawal): kotlin.ULong
	@kotlin.jvm.JvmName("total") fun total(): kotlin.ULong
	fun add(other: moq.StatsWithdrawals): moq.StatsWithdrawals
	fun regressed(previous: moq.StatsWithdrawals): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsWithdrawals
	}
}
class TransportReceiveWindow internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getConnectionGet") val connectionGet: rust2.std.NonZeroU64?
	@kotlin.jvm.JvmName("connectionSet") fun connectionSet(value: rust2.std.NonZeroU64?): moq.TransportReceiveWindow
	@get:kotlin.jvm.JvmName("getStreamGet") val streamGet: kotlin.ULong
	@kotlin.jvm.JvmName("streamSet") fun streamSet(value: kotlin.ULong): moq.TransportReceiveWindow
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(connection: rust2.std.NonZeroU64?, stream: kotlin.ULong): moq.TransportReceiveWindow
	}
}
class TransportLimits internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getReceiveWindowGet") val receiveWindowGet: rust2.std.NonZeroU64?
	@kotlin.jvm.JvmName("receiveWindowSet") fun receiveWindowSet(value: rust2.std.NonZeroU64?): moq.TransportLimits
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TransportLimits
	}
}
@kotlin.jvm.JvmInline value class BandwidthRate internal constructor(internal val bits: Long) : kotlin.Comparable<BandwidthRate> {
	fun debug(): kotlin.String
	fun partialCompareTo(other: moq.BandwidthRate): kotlin.Int?
	override fun compareTo(other: moq.BandwidthRate): kotlin.Int
	fun asBps(): kotlin.ULong
	fun scaled(factor: kotlin.Double): moq.BandwidthRate
	fun absDiff(other: moq.BandwidthRate): moq.BandwidthRate
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default-kotlin") fun default(): moq.BandwidthRate
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getZERO-kotlin") val ZERO: moq.BandwidthRate
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromBps-kotlin") fun fromBps(bps: kotlin.ULong): moq.BandwidthRate
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromKbps-kotlin") fun fromKbps(kbps: kotlin.ULong): moq.BandwidthRate
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromMbps-kotlin") fun fromMbps(mbps: kotlin.ULong): moq.BandwidthRate
	}
}
data class DatagramDatagram(val timestamp: moq.Timestamp, val payload: rust2.std.Bytes) {
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(timestamp: moq.Timestamp, payload: rust2.std.Bytes): moq.DatagramDatagram
	}
}
data class FrameInfo(@get:kotlin.jvm.JvmName("getSize") val size: kotlin.ULong, val timestamp: moq.Timestamp) {
	fun debug(): kotlin.String
	companion object {}
}
data class FrameFrame(val timestamp: moq.Timestamp, val payload: rust2.std.Bytes, @get:kotlin.jvm.JvmName("getCreated-kotlin") val created: moq.ClockInstant) {
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(timestamp: moq.Timestamp, payload: rust2.std.Bytes): moq.FrameFrame
	}
}
data class GroupInfo(@get:kotlin.jvm.JvmName("getStart") val start: kotlin.ULong) : kotlin.Comparable<GroupInfo> {
	fun debug(): kotlin.String
	fun partialCompareTo(other: moq.GroupInfo): kotlin.Int?
	override fun compareTo(other: moq.GroupInfo): kotlin.Int
	companion object {}
}
class TrackPosition internal constructor() : kotlin.Comparable<TrackPosition> {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.TrackPosition): kotlin.Int?
	override fun compareTo(other: moq.TrackPosition): kotlin.Int
	@get:kotlin.jvm.JvmName("getGroupGet") val groupGet: kotlin.ULong
	@kotlin.jvm.JvmName("groupSet") fun groupSet(value: kotlin.ULong): moq.TrackPosition
	@get:kotlin.jvm.JvmName("getFrameGet") val frameGet: kotlin.ULong
	@kotlin.jvm.JvmName("frameSet") fun frameSet(value: kotlin.ULong): moq.TrackPosition
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TrackPosition
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(group: kotlin.ULong, frame: kotlin.ULong): moq.TrackPosition
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("group") fun group(group: kotlin.ULong): moq.TrackPosition
	}
}
data class TrackRange(val start: moq.TrackStart, @get:kotlin.jvm.JvmName("getEnd") val end: kotlin.ULong?, val priority: kotlin.Byte, val order: moq.TrackOrder) : kotlin.Comparable<TrackRange> {
	fun debug(): kotlin.String
	fun partialCompareTo(other: moq.TrackRange): kotlin.Int?
	override fun compareTo(other: moq.TrackRange): kotlin.Int
	fun withPriority(priority: kotlin.Byte): moq.TrackRange
	fun withOrder(order: moq.TrackOrder): moq.TrackRange
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TrackRange
		@kotlin.jvm.JvmStatic val ALL: moq.TrackRange
	}
}
@kotlin.jvm.JvmInline value class OriginCost internal constructor(internal val bits: Long) : kotlin.Comparable<OriginCost> {
	fun debug(): kotlin.String
	fun partialCompareTo(other: moq.OriginCost): kotlin.Int?
	override fun compareTo(other: moq.OriginCost): kotlin.Int
	fun value(): kotlin.ULong
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default-kotlin") fun default(): moq.OriginCost
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") fun new(cost: kotlin.ULong): moq.OriginCost
	}
}
@kotlin.jvm.JvmInline value class OriginPriority internal constructor(internal val bits: Long) : kotlin.Comparable<OriginPriority> {
	fun debug(): kotlin.String
	fun partialCompareTo(other: moq.OriginPriority): kotlin.Int?
	override fun compareTo(other: moq.OriginPriority): kotlin.Int
	fun value(): kotlin.Byte
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default-kotlin") fun default(): moq.OriginPriority
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") fun new(priority: kotlin.Byte): moq.OriginPriority
	}
}
data class HangHealthLimitsF64(val degraded: kotlin.Double, val unhealthy: kotlin.Double) {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
data class HangHealthLimitsDuration(val degraded: rust2.std.Duration, val unhealthy: rust2.std.Duration) {
	fun debug(): kotlin.String
}
data class HangCatalogAac(@get:kotlin.jvm.JvmName("getProfile") val profile: kotlin.UByte) {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
class HangCatalogClock internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun wall(): moq.Timestamp
	@kotlin.jvm.JvmName("wallClock-kotlin") @kotlin.jvm.Throws(HangErrorException::class) fun wallClock(pts: moq.Timestamp): moq.ClockWall
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(HangErrorException::class) fun new(wall: moq.Timestamp): moq.HangCatalogClock
	}
}
@kotlin.jvm.JvmInline value class HangCatalogPriorities internal constructor(internal val bits: Long) {
	fun debug(): kotlin.String
	val catalogGet: kotlin.Byte
	fun catalogSet(value: kotlin.Byte): moq.HangCatalogPriorities
	val textGet: kotlin.Byte
	fun textSet(value: kotlin.Byte): moq.HangCatalogPriorities
	val audioGet: kotlin.Byte
	fun audioSet(value: kotlin.Byte): moq.HangCatalogPriorities
	val videoGet: kotlin.Byte
	fun videoSet(value: kotlin.Byte): moq.HangCatalogPriorities
	companion object {}
}
data class HangCatalogAv1(@get:kotlin.jvm.JvmName("getProfile") val profile: kotlin.UByte, @get:kotlin.jvm.JvmName("getLevel") val level: kotlin.UByte, @get:kotlin.jvm.JvmName("getTier-kotlin") val tier: rust2.std.Scalar, @get:kotlin.jvm.JvmName("getBitdepth") val bitdepth: kotlin.UByte, val monoChrome: kotlin.Boolean, val chromaSubsamplingX: kotlin.Boolean, val chromaSubsamplingY: kotlin.Boolean, @get:kotlin.jvm.JvmName("getChromaSamplePosition") val chromaSamplePosition: kotlin.UByte, @get:kotlin.jvm.JvmName("getColorPrimaries") val colorPrimaries: kotlin.UByte, @get:kotlin.jvm.JvmName("getTransferCharacteristics") val transferCharacteristics: kotlin.UByte, @get:kotlin.jvm.JvmName("getMatrixCoefficients") val matrixCoefficients: kotlin.UByte, val fullRange: kotlin.Boolean) {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogAv1
		@kotlin.jvm.JvmStatic val PREFIX: rust2.std.Str
	}
}
data class HangCatalogMastering(val red: moq.HangCatalogChromaticity, val green: moq.HangCatalogChromaticity, val blue: moq.HangCatalogChromaticity, val white: moq.HangCatalogChromaticity, val maxLuminance: kotlin.Double, val minLuminance: kotlin.Double) {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
data class HangCatalogChromaticity(val x: kotlin.Double, val y: kotlin.Double) {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
data class HangCatalogContentLight(@get:kotlin.jvm.JvmName("getMaxCll") val maxCll: kotlin.UShort, @get:kotlin.jvm.JvmName("getMaxFall") val maxFall: kotlin.UShort) {
	fun debug(): kotlin.String
	companion object {}
}
data class HangCatalogH264(val inline: kotlin.Boolean, @get:kotlin.jvm.JvmName("getProfile") val profile: kotlin.UByte, @get:kotlin.jvm.JvmName("getConstraints") val constraints: kotlin.UByte, @get:kotlin.jvm.JvmName("getLevel") val level: kotlin.UByte) {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
data class HangCatalogH265(val inBand: kotlin.Boolean, @get:kotlin.jvm.JvmName("getProfileSpace") val profileSpace: kotlin.UByte, @get:kotlin.jvm.JvmName("getProfileIdc") val profileIdc: kotlin.UByte, val profileCompatibilityFlags: ArrayU8x4, val tierFlag: kotlin.Boolean, @get:kotlin.jvm.JvmName("getLevelIdc") val levelIdc: kotlin.UByte, val constraintFlags: ArrayU8x6) {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
data class HangCatalogVp9(@get:kotlin.jvm.JvmName("getProfile") val profile: kotlin.UByte, @get:kotlin.jvm.JvmName("getLevel") val level: kotlin.UByte, @get:kotlin.jvm.JvmName("getBitDepth") val bitDepth: kotlin.UByte, @get:kotlin.jvm.JvmName("getChromaSubsampling") val chromaSubsampling: kotlin.UByte, @get:kotlin.jvm.JvmName("getColorPrimaries") val colorPrimaries: kotlin.UByte, @get:kotlin.jvm.JvmName("getTransferCharacteristics") val transferCharacteristics: kotlin.UByte, @get:kotlin.jvm.JvmName("getMatrixCoefficients") val matrixCoefficients: kotlin.UByte, val fullRange: kotlin.Boolean) {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogVp9
	}
}
data class HangCatalogDisplay(@get:kotlin.jvm.JvmName("getWidth") val width: kotlin.UInt, @get:kotlin.jvm.JvmName("getHeight") val height: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {}
}
data class HangContainerFrame(val timestamp: moq.Timestamp, val payload: rust2.std.Bytes) {
	fun debug(): kotlin.String
	@kotlin.jvm.Throws(HangErrorException::class) fun encode(buf: rust2.std.Mut<rust2.std.Bytes>)
	@kotlin.jvm.Throws(HangErrorException::class) fun writeTo(group: moq.GroupProducer)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun decode(buf: rust2.std.Bytes): moq.HangContainerFrame
	}
}
data class MuxContainerFrame(val timestamp: moq.Timestamp, val decode: moq.Timestamp?, val duration: moq.Timestamp?, val payload: rust2.std.Bytes, val keyframe: kotlin.Boolean) {
	fun debug(): kotlin.String
}
data class MuxContainerTimestampRewind(val timestamp: moq.Timestamp, val floor: moq.Timestamp) {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
data class MuxContainerDelay(val min: rust2.std.Duration?, val max: rust2.std.Duration?) {
	fun debug(): kotlin.String
	fun withMin(min: rust2.std.Duration?): moq.MuxContainerDelay
	fun withMax(max: rust2.std.Duration?): moq.MuxContainerDelay
	fun subscription(subscription: moq.TrackSubscription): moq.TrackSubscription
	fun update(current: moq.TrackSubscriptionRef, subscription: moq.TrackSubscription): moq.TrackSubscription
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerDelay
	}
}
data class MuxContainerPlayout(val delay: moq.MuxContainerDelay, val warmup: rust2.std.Duration) {
	fun debug(): kotlin.String
	fun subscription(subscription: moq.TrackSubscription): moq.TrackSubscription
	fun consumerHangWire(track: moq.TrackSubscriber, format: moq.MuxCatalogHangWire): moq.MuxContainerConsumerHangWire
	fun consumerCtsWire(track: moq.TrackSubscriber, format: moq.MuxContainerCtsWire): moq.MuxContainerConsumerCtsWire
	fun consumerFmp4Wire(track: moq.TrackSubscriber, format: moq.MuxContainerFmp4Wire): moq.MuxContainerConsumerFmp4Wire
	fun consumerLegacyWire(track: moq.TrackSubscriber, format: moq.MuxContainerLegacyWire): moq.MuxContainerConsumerLegacyWire
	fun consumerLocWire(track: moq.TrackSubscriber, format: moq.MuxContainerLocWire): moq.MuxContainerConsumerLocWire
	fun consumerRawWire(track: moq.TrackSubscriber, format: moq.MuxContainerRawWire): moq.MuxContainerConsumerRawWire
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerPlayout
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(delay: moq.MuxContainerDelay, warmup: rust2.std.Duration): moq.MuxContainerPlayout
	}
}
data class MuxCodecFlacConfig(@get:kotlin.jvm.JvmName("getMinBlockSize") val minBlockSize: kotlin.UShort, @get:kotlin.jvm.JvmName("getMaxBlockSize") val maxBlockSize: kotlin.UShort, @get:kotlin.jvm.JvmName("getMinFrameSize") val minFrameSize: kotlin.UInt, @get:kotlin.jvm.JvmName("getMaxFrameSize") val maxFrameSize: kotlin.UInt, @get:kotlin.jvm.JvmName("getSampleRate") val sampleRate: kotlin.UInt, @get:kotlin.jvm.JvmName("getChannelCount") val channelCount: kotlin.UInt, @get:kotlin.jvm.JvmName("getBitsPerSample") val bitsPerSample: kotlin.UInt, @get:kotlin.jvm.JvmName("getTotalSamples") val totalSamples: kotlin.ULong, val md5: ArrayU8x16) {
	fun debug(): kotlin.String
	fun encodeStreamInfo(): rust2.std.Bytes
	fun description(): rust2.std.Bytes
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxCodecFlacErrorException::class) fun parseStreamInfo(buf: rust2.std.Mut<rust2.std.Bytes>): moq.MuxCodecFlacConfig
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxCodecFlacErrorException::class) fun parse(buf: rust2.std.Mut<rust2.std.Bytes>): moq.MuxCodecFlacConfig
	}
}
data class MuxCodecH264Sps(@get:kotlin.jvm.JvmName("getProfile") val profile: kotlin.UByte, @get:kotlin.jvm.JvmName("getConstraints") val constraints: kotlin.UByte, @get:kotlin.jvm.JvmName("getLevel") val level: kotlin.UByte, @get:kotlin.jvm.JvmName("getCodedWidth") val codedWidth: kotlin.UInt, @get:kotlin.jvm.JvmName("getCodedHeight") val codedHeight: kotlin.UInt) {
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxCodecH264ErrorException::class) fun parse(nal: rust2.std.Bytes): moq.MuxCodecH264Sps
	}
}
data class MuxCodecMp3Config(@get:kotlin.jvm.JvmName("getSampleRate") val sampleRate: kotlin.UInt, @get:kotlin.jvm.JvmName("getChannelCount") val channelCount: kotlin.UInt) {
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxCodecMp3ErrorException::class) fun parse(data: rust2.std.Bytes): moq.MuxCodecMp3Config
	}
}
class MuxCodecOpusMapping internal constructor() {
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("family") fun family(): kotlin.UByte
	@kotlin.jvm.JvmName("streams") fun streams(): kotlin.UByte
	@kotlin.jvm.JvmName("coupled") fun coupled(): kotlin.UByte
	fun table(): rust2.std.Bytes
}
data class MuxContainerCtsWire(val _0: moq.MuxContainerKind)
data class MuxContainerFmp4Fragment(val data: rust2.std.Bytes, val independent: kotlin.Boolean, val duration: rust2.std.Duration) {
	fun debug(): kotlin.String
}
data class MuxContainerLegacyWire(val _0: moq.MuxContainerKind)
data class MuxContainerLocWire(val _0: moq.MuxContainerKind)
data class MuxContainerMp4Chapter(val time: moq.Timestamp, val title: rust2.std.Str) {
	fun debug(): kotlin.String
}
data class MuxContainerRawWire(val _0: moq.MuxContainerKind)
data class MuxContainerTsDescriptor(@get:kotlin.jvm.JvmName("getTag") val tag: kotlin.UByte, val data: rust2.std.Bytes) {
	fun debug(): kotlin.String
	companion object {}
}
data class RustlsClientTicketRequest(@get:kotlin.jvm.JvmName("getNewSessionCount") val newSessionCount: kotlin.UByte, @get:kotlin.jvm.JvmName("getResumptionCount") val resumptionCount: kotlin.UByte) {
	fun debug(): kotlin.String
	companion object {}
}
data class RustlsCryptoHpkeHpkePublicKey(val _0: rust2.std.Bytes) {
	fun debug(): kotlin.String
}
class IoErrorKind internal constructor() : kotlin.Comparable<IoErrorKind> {
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.IoErrorKind): kotlin.Int?
	override fun compareTo(other: moq.IoErrorKind): kotlin.Int
}
enum class EncodeError(internal val value: Int) {
	BOUNDS_EXCEEDED(0),
	TOO_LARGE(1),
	SHORT(2),
	INVALID_STATE(3),
	TOO_MANY(4),
	VERSION(5),
	UNSUPPORTED(6);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
sealed class InvalidPrefix {
	data class Wildcard(val _0: rust2.std.Str) : InvalidPrefix()
	data object EmptySegment : InvalidPrefix()
	data class InvalidSegment(val _0: rust2.std.Str) : InvalidPrefix()
	data object TooManySegments : InvalidPrefix()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
sealed class SessionError {
	data object Cancel : SessionError()
	data object Internal : SessionError()
	data object Unauthorized : SessionError()
	data object Expired : SessionError()
	data object ProtocolViolation : SessionError()
	data object TooManyRequests : SessionError()
	data object GoawayTimeout : SessionError()
	data object Timeout : SessionError()
	data object Version : SessionError()
	data object MalformedAuthToken : SessionError()
	data class App(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UShort) : SessionError() {
		companion object {}
	}
	data class Unknown(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UInt) : SessionError() {
		companion object {}
	}
	data object Unsupported : SessionError()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("toCode") fun toCode(): kotlin.UInt
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromCode") fun fromCode(code: kotlin.UInt): moq.SessionError
	}
}
sealed class StreamError {
	data class Session(val _0: moq.SessionError) : StreamError()
	data object Internal : StreamError()
	data object Cancel : StreamError()
	data object DeliveryTimeout : StreamError()
	data object NotSupported : StreamError()
	data object ControlTimeout : StreamError()
	data object GoingAway : StreamError()
	data object TooFarBehind : StreamError()
	data object MalformedTrack : StreamError()
	data object NotFound : StreamError()
	data object Unroutable : StreamError()
	data object Old : StreamError()
	data object Evicted : StreamError()
	data object WrongSize : StreamError()
	data object FrameTooLarge : StreamError()
	data object GroupTooLarge : StreamError()
	data object TimestampMismatch : StreamError()
	data object Skip : StreamError()
	data object Unauthorized : StreamError()
	data class App(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UShort) : StreamError() {
		companion object {}
	}
	data class Unknown(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UInt) : StreamError() {
		companion object {}
	}
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("toCode") fun toCode(): kotlin.UInt
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromCode") fun fromCode(code: kotlin.UInt): moq.StreamError
	}
}
enum class Retry(internal val value: Int) {
	SAME(0),
	REROUTE(1),
	NEVER(2);
	fun debug(): kotlin.String
	companion object {}
}
enum class ClockMissedTickBehavior(internal val value: Int) {
	BURST(0),
	DELAY(1),
	SKIP(2);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.ClockMissedTickBehavior
	}
}
enum class TokioConnectError(internal val value: Int) {
	UNAUTHORIZED(0),
	FORBIDDEN(1);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun isAuth(): kotlin.Boolean
	companion object {}
}
enum class TokioRestart(internal val value: Int) {
	REDIAL(0),
	HANDOFF(1);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioRestart
	}
}
enum class TokioTransport(internal val value: Int) {
	QUIC(0),
	WEB_SOCKET(1),
	TCP(2),
	UNIX(3),
	WEB_TRANSPORT(4),
	TLS(5);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun asStr(): BorrowedStr
	companion object {}
}
enum class PathError(internal val value: Int) {
	TOO_LONG(0),
	EMPTY_SEGMENT(1),
	INVALID_ESCAPE(2),
	TOO_DEEP(3);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
enum class SetupRole(internal val value: Int) {
	PUBLISHER(0),
	SUBSCRIBER(1);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun asStr(): BorrowedStr
	companion object {}
}
enum class ReconnectVerdict(internal val value: Int) {
	RETRY(0),
	UNUSABLE(1),
	SETTLED(2);
	fun debug(): kotlin.String
	companion object {}
}
enum class ReconnectConfigError(internal val value: Int) {
	EMPTY(0),
	HEALTHY(1);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
enum class ReconnectRedirect(internal val value: Int) {
	FOLLOW(0),
	SAME_HOST(1),
	IGNORE(2);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.ReconnectRedirect
	}
}
enum class StatsRole(internal val value: Int) {
	PUBLISHER(0),
	SUBSCRIBER(1);
	fun debug(): kotlin.String
	fun asStr(): BorrowedStr
	companion object {}
}
enum class StatsMessage(internal val value: Int) {
	SESSION(0),
	ANNOUNCE(1),
	TRACK_INFO(2),
	SUBSCRIBE(3),
	FETCH(4),
	PROBE(5),
	AUTH(6),
	GOAWAY(7),
	OTHER(8);
	fun debug(): kotlin.String
	fun asStr(): BorrowedStr
	companion object {}
}
enum class StatsFailure(internal val value: Int) {
	IDLE_TIMEOUT(0),
	TRANSPORT(1),
	APPLICATION(2),
	EXPIRED(3);
	fun debug(): kotlin.String
	fun asStr(): BorrowedStr
	companion object {
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<moq.StatsFailure>
	}
}
enum class StatsRefusalKind(internal val value: Int) {
	REFUSED(0),
	UNAVAILABLE(1),
	REQUEST(2),
	FORBIDDEN(3),
	MEMBERSHIP(4),
	EXPIRED(5);
	fun debug(): kotlin.String
	fun asStr(): BorrowedStr
	companion object {
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<moq.StatsRefusalKind>
	}
}
enum class StatsRouteClose(internal val value: Int) {
	STALLED(0),
	OVERRUN(1),
	MALFORMED(2),
	ROLE(3),
	UNASKED(4),
	OTHER(5);
	fun debug(): kotlin.String
	fun asStr(): BorrowedStr
	companion object {
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<moq.StatsRouteClose>
	}
}
enum class StatsRouteRefusal(internal val value: Int) {
	PATH(0),
	SCOPE(1),
	LOOPED(2);
	fun debug(): kotlin.String
	fun asStr(): BorrowedStr
	companion object {
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<moq.StatsRouteRefusal>
	}
}
enum class StatsWithdrawal(internal val value: Int) {
	DEAD(0),
	DRAIN(1);
	fun debug(): kotlin.String
	fun asStr(): BorrowedStr
	companion object {
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<moq.StatsWithdrawal>
	}
}
enum class TransportAddress(internal val value: Int) {
	URI(0),
	SETUP(1);
	fun debug(): kotlin.String
	companion object {}
}
sealed class TransportLimitsError {
	data object Unsupported : TransportLimitsError()
	data class Refused(val _0: rust2.std.Str) : TransportLimitsError()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
enum class TransportLiveness(internal val value: Int) {
	LIVE(0),
	STALE(1);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TransportLiveness
	}
}
enum class TransportCloseKind(internal val value: Int) {
	TRANSPORT(0),
	IDLE_TIMEOUT(1),
	CLOSED(2),
	EVICTED(3);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TransportCloseKind
	}
}
enum class BroadcastKind(internal val value: Int) {
	TRACK(0),
	DATAGRAMS(1);
	fun debug(): kotlin.String
	companion object {}
}
enum class TrackCompression(internal val value: Int) {
	NONE(0),
	DEFLATE(1);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TrackCompression
	}
}
enum class TrackOrder(internal val value: Int) {
	ASCENDING(0),
	DESCENDING(1);
	fun debug(): kotlin.String
	fun partialCompareTo(other: moq.TrackOrder): kotlin.Int?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TrackOrder
	}
}
sealed class TrackStart : kotlin.Comparable<TrackStart> {
	data object Oldest : TrackStart()
	data class Time(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.ULong) : TrackStart() {
		companion object {}
	}
	data class Live(val min: rust2.std.Duration?, val max: rust2.std.Duration?) : TrackStart()
	fun debug(): kotlin.String
	fun partialCompareTo(other: moq.TrackStart): kotlin.Int?
	override fun compareTo(other: moq.TrackStart): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic val LATEST: moq.TrackStart
	}
}
enum class OriginLink(internal val value: Int) {
	LOCAL(0),
	PEER(1),
	UPSTREAM(2);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.OriginLink
	}
}
enum class OriginRouteKind(internal val value: Int) {
	START(0),
	UPDATE(1),
	END(2),
	OFFLINE(3),
	RESTART(4);
	fun debug(): kotlin.String
	companion object {}
}
enum class HangHealthVerdict(internal val value: Int) {
	UNKNOWN(0),
	HEALTHY(1),
	DEGRADED(2),
	UNHEALTHY(3);
	fun debug(): kotlin.String
	fun partialCompareTo(other: moq.HangHealthVerdict): kotlin.Int?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangHealthVerdict
	}
}
enum class HangHealthRole(internal val value: Int) {
	PUBLISHER(0),
	VIEWER(1);
	fun debug(): kotlin.String
	companion object {}
}
enum class HangHealthReset(internal val value: Int) {
	DECREASE(0),
	REPLACED(1);
	fun debug(): kotlin.String
	companion object {}
}
enum class HangHealthInput(internal val value: Int) {
	RTT(0),
	LOSS(1),
	HEADROOM(2),
	SKIPPED(3),
	LATE(4),
	ERRORS(5),
	STALLED(6);
	fun debug(): kotlin.String
	companion object {}
}
sealed class HangCatalogAudioCodec {
	data class Aac(val _0: moq.HangCatalogAac) : HangCatalogAudioCodec()
	data object Opus : HangCatalogAudioCodec()
	data object Pcm : HangCatalogAudioCodec()
	data object Flac : HangCatalogAudioCodec()
	data object Mp3 : HangCatalogAudioCodec()
	data object Mp2 : HangCatalogAudioCodec()
	data object Ac3 : HangCatalogAudioCodec()
	data object Ec3 : HangCatalogAudioCodec()
	data class Unknown(val _0: rust2.std.Str) : HangCatalogAudioCodec()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun kind(): moq.HangCatalogAudioCodecKind
}
enum class HangCatalogAudioCodecKind(internal val value: Int) {
	AAC(0),
	OPUS(1),
	UNKNOWN(2),
	FLAC(3),
	MP3(4),
	PCM(5),
	AC3(6),
	EC3(7);
	fun debug(): kotlin.String
	companion object {}
}
sealed class HangCatalogAudioLayout {
	data object Ambisonic : HangCatalogAudioLayout()
	data class Unknown(val _0: rust2.std.Str) : HangCatalogAudioLayout()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
sealed class HangCatalogMode {
	data object Snapshot : HangCatalogMode()
	data object Stream : HangCatalogMode()
	data class Unknown(val _0: rust2.std.Str) : HangCatalogMode()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
sealed class HangCatalogTextFormat {
	data object Vtt : HangCatalogTextFormat()
	data object Ttml : HangCatalogTextFormat()
	data object Utf8 : HangCatalogTextFormat()
	data class Unknown(val _0: rust2.std.Str) : HangCatalogTextFormat()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogTextFormat
	}
}
sealed class HangCatalogTextRole {
	data object Subtitle : HangCatalogTextRole()
	data object Caption : HangCatalogTextRole()
	data class Unknown(val _0: rust2.std.Str) : HangCatalogTextRole()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogTextRole
	}
}
sealed class HangCatalogVideoCodec {
	data class H264(val _0: moq.HangCatalogH264) : HangCatalogVideoCodec()
	data class H265(val _0: moq.HangCatalogH265) : HangCatalogVideoCodec()
	data class Vp9(val _0: moq.HangCatalogVp9) : HangCatalogVideoCodec()
	data class Av1(val _0: moq.HangCatalogAv1) : HangCatalogVideoCodec()
	data object Vp8 : HangCatalogVideoCodec()
	data class Unknown(val _0: rust2.std.Str) : HangCatalogVideoCodec()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun kind(): moq.HangCatalogVideoCodecKind
}
enum class HangCatalogVideoCodecKind(internal val value: Int) {
	H264(0),
	H265(1),
	VP8(2),
	VP9(3),
	AV1(4),
	UNKNOWN(5);
	fun debug(): kotlin.String
	companion object {}
}
enum class HangCatalogColorRange(internal val value: Int) {
	LIMITED(0),
	FULL(1);
	fun debug(): kotlin.String
	companion object {}
}
sealed class HangCatalogStereo {
	data object Mono : HangCatalogStereo()
	data object LeftRight : HangCatalogStereo()
	data object TopBottom : HangCatalogStereo()
	data class Unknown(val _0: rust2.std.Str) : HangCatalogStereo()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
enum class HangCatalogOrientation(internal val value: Int) {
	LANDSCAPE(0),
	PORTRAIT(1);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("of_") fun of_(width: kotlin.UInt, height: kotlin.UInt): moq.HangCatalogOrientation?
	}
}
enum class MuxCatalogCatalogFormat(internal val value: Int) {
	HANG(0),
	MSF(1);
	fun debug(): kotlin.String
	fun extension(): BorrowedStr
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCatalogCatalogFormat
		@kotlin.jvm.JvmStatic val DEFAULT: moq.MuxCatalogCatalogFormat
		@kotlin.jvm.JvmStatic fun detect(name: rust2.std.Str): moq.MuxCatalogCatalogFormat?
	}
}
enum class MuxContainerKind(internal val value: Int) {
	AUDIO(0),
	VIDEO(1),
	DATA(2);
	fun debug(): kotlin.String
	companion object {}
}
sealed class MuxContainerReorderError {
	data class Depth(@get:kotlin.jvm.JvmName("getReorder") val reorder: kotlin.UByte, @get:kotlin.jvm.JvmName("getMax") val max: kotlin.UInt, val codec: rust2.std.Str) : MuxContainerReorderError() {
		companion object {}
	}
	data class Deepened(@get:kotlin.jvm.JvmName("getDeclared") val declared: kotlin.UByte, @get:kotlin.jvm.JvmName("getReorder") val reorder: kotlin.UByte) : MuxContainerReorderError() {
		companion object {}
	}
	data class Reordered(@get:kotlin.jvm.JvmName("get_0-kotlin") val _0: rust2.std.USize) : MuxContainerReorderError() {
		companion object {}
	}
	data object Presentation : MuxContainerReorderError()
	data object Tie : MuxContainerReorderError()
	data object Undrained : MuxContainerReorderError()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
enum class MuxImportAudioFormat(internal val value: Int) {
	AAC(0),
	OPUS(1),
	FLAC(2),
	MP3(3);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun trackSuffix(): BorrowedStr
	companion object {}
}
enum class MuxImportContainerFormat(internal val value: Int) {
	FMP4(0),
	MKV(1),
	TS(2),
	FLV(3);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
sealed class MuxImportFormat {
	data class Audio(val _0: moq.MuxImportAudioFormat) : MuxImportFormat()
	data class Video(val _0: moq.MuxImportVideoFormat) : MuxImportFormat()
	data class Container(val _0: moq.MuxImportContainerFormat) : MuxImportFormat()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun kind(): moq.MuxImportKind
}
enum class MuxImportKind(internal val value: Int) {
	AUDIO(0),
	VIDEO(1),
	CONTAINER(2);
	fun debug(): kotlin.String
	fun name_(): BorrowedStr
	companion object {}
}
enum class MuxImportVideoFormat(internal val value: Int) {
	AVC1(0),
	H264(1),
	HVC1(2),
	H265(3),
	AV01(4),
	VP8(5),
	VP9(6);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun trackSuffix(): BorrowedStr
	companion object {}
}
sealed class MuxRateTarget {
	data class Enabled(@get:kotlin.jvm.JvmName("get_0-kotlin") val _0: moq.BandwidthRate) : MuxRateTarget() {
		companion object {}
	}
	data object Disabled : MuxRateTarget()
	fun debug(): kotlin.String
}
sealed class TokioListenBind {
	data class Addr(val _0: rust2.std.SocketAddr) : TokioListenBind()
	data class Host(val _0: rust2.std.Str, @get:kotlin.jvm.JvmName("get_1") val _1: kotlin.UShort) : TokioListenBind() {
		companion object {}
	}
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	@kotlin.jvm.Throws(IoErrorException::class) fun resolve(): rust2.std.SocketAddr
}
sealed class TransportMemoryError {
	data class Session(@get:kotlin.jvm.JvmName("getCode") val code: kotlin.UInt, val reason: rust2.std.Str) : TransportMemoryError() {
		companion object {}
	}
	data class Reset(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UInt) : TransportMemoryError() {
		companion object {}
	}
	data class Stopped(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UInt) : TransportMemoryError() {
		companion object {}
	}
	data object Closed : TransportMemoryError()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
sealed class MuxCatalogMsfError {
	data class UnresolvableNamespace(val name: rust2.std.Str, val namespace: rust2.std.Str) : MuxCatalogMsfError()
	data object InvalidUtf8 : MuxCatalogMsfError()
	data object ParseFrame : MuxCatalogMsfError()
	data class MissingCmafInit(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class MalformedInitData(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class MissingVideoCodec(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class MissingAudioCodec(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class UnsupportedPackaging(val name: rust2.std.Str, val packaging: rust2.std.Str) : MuxCatalogMsfError()
	data class MissingTextCodec(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class InvalidVideoCodec(val name: rust2.std.Str, val codec: rust2.std.Str) : MuxCatalogMsfError()
	data class InvalidAudioCodec(val name: rust2.std.Str, val codec: rust2.std.Str) : MuxCatalogMsfError()
	data class MissingAudioParams(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class UnsupportedDerivationPackaging(val name: rust2.std.Str, val packaging: rust2.std.Str) : MuxCatalogMsfError()
	data class MalformedAac(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class MalformedOpus(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class MalformedFlac(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class OpusTrailingBytes(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class UnsupportedDerivationCodec(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class MalformedInitSegment(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class MissingInitMoov(val _0: rust2.std.Str) : MuxCatalogMsfError()
	data class MissingAudioSampleEntry(val _0: rust2.std.Str) : MuxCatalogMsfError()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
enum class MuxCodecFlacError(internal val value: Int) {
	SHORT(0),
	INVALID_MARKER(1),
	MISSING_STREAM_INFO(2);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
sealed class MuxCodecLegacyError {
	data object Ac3HeaderTooShort : MuxCodecLegacyError()
	data object Ac3MissingSyncWord : MuxCodecLegacyError()
	data object Ac3InvalidFrameSizeCode : MuxCodecLegacyError()
	data class Ac3UnsupportedBsid(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : MuxCodecLegacyError() {
		companion object {}
	}
	data object Ac3ReservedSampleRate : MuxCodecLegacyError()
	data object Eac3HeaderTooShort : MuxCodecLegacyError()
	data object Eac3MissingSyncWord : MuxCodecLegacyError()
	data class Eac3NotEac3Bsid(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : MuxCodecLegacyError() {
		companion object {}
	}
	data object Eac3ReservedStreamType : MuxCodecLegacyError()
	data object Eac3DependentSubstream : MuxCodecLegacyError()
	data class Eac3AdditionalSubstream(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : MuxCodecLegacyError() {
		companion object {}
	}
	data class Eac3FrameShorterThanHeader(@get:kotlin.jvm.JvmName("get_0-kotlin") val _0: rust2.std.USize) : MuxCodecLegacyError() {
		companion object {}
	}
	data object Eac3ReservedSampleRate : MuxCodecLegacyError()
	data object Mp2HeaderTooShort : MuxCodecLegacyError()
	data object Mp2MissingSync : MuxCodecLegacyError()
	data object Mp2ReservedVersion : MuxCodecLegacyError()
	data object Mp2NotLayerIi : MuxCodecLegacyError()
	data object Mp2ReservedSampleRate : MuxCodecLegacyError()
	data object Mp2InvalidBitrate : MuxCodecLegacyError()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
enum class MuxCodecMp3Error(internal val value: Int) {
	HEADER_TOO_SHORT(0),
	MISSING_SYNC(1),
	RESERVED_VERSION(2),
	NOT_LAYER3(3),
	RESERVED_SAMPLE_RATE(4);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
sealed class MuxCodecOpusError {
	data object HeadTooShort : MuxCodecOpusError()
	data object InvalidSignature : MuxCodecOpusError()
	data class UnsupportedVersion(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : MuxCodecOpusError() {
		companion object {}
	}
	data class UnsupportedChannelCount(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UInt) : MuxCodecOpusError() {
		companion object {}
	}
	data object MappingTableTooShort : MuxCodecOpusError()
	data object InvalidMappingTable : MuxCodecOpusError()
	data class UnsupportedMappingFamily(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : MuxCodecOpusError() {
		companion object {}
	}
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
enum class MuxCodecVp8Error(internal val value: Int) {
	FRAME_TOO_SHORT(0),
	KEYFRAME_HEADER_TOO_SHORT(1),
	START_CODE_MISMATCH(2),
	EMPTY_FRAME(3);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
enum class MuxCodecVp9Error(internal val value: Int) {
	INVALID_FRAME_MARKER(0),
	INVALID_SYNC_CODE(1),
	TRUNCATED(2),
	EMPTY_FRAME(3);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	companion object {}
}
sealed class MuxContainerFmp4Chunk {
	data class Init(val _0: rust2.std.Bytes) : MuxContainerFmp4Chunk()
	data class Fragment(val _0: moq.MuxContainerFmp4Fragment) : MuxContainerFmp4Chunk()
	fun debug(): kotlin.String
	fun data(): rust2.std.Bytes
	fun intoData(): rust2.std.Bytes
	fun init(): rust2.std.Bytes?
	fun fragment(): moq.MuxContainerFmp4Fragment?
}
enum class MuxContainerTsFraming(internal val value: Int) {
	SECTION(0);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsFraming
	}
}
sealed class MuxContainerTsStep {
	data class Rewind(val by: rust2.std.Duration, val flagged: kotlin.Boolean) : MuxContainerTsStep()
	data class Leap(val by: rust2.std.Duration) : MuxContainerTsStep()
	data class Identity(@get:kotlin.jvm.JvmName("getTransportStreamId") val transportStreamId: kotlin.UShort, @get:kotlin.jvm.JvmName("getProgramNumber") val programNumber: kotlin.UShort) : MuxContainerTsStep() {
		companion object {}
	}
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
sealed class MuxCodecAacAdtsError {
	data object Truncated : MuxCodecAacAdtsError()
	data object Syncword : MuxCodecAacAdtsError()
	data object SampleRate : MuxCodecAacAdtsError()
	data object FrameLength : MuxCodecAacAdtsError()
	data object PacketLength : MuxCodecAacAdtsError()
	data class ObjectType(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : MuxCodecAacAdtsError() {
		companion object {}
	}
	data class Rate(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UInt) : MuxCodecAacAdtsError() {
		companion object {}
	}
	data class ChannelConfig(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UByte) : MuxCodecAacAdtsError() {
		companion object {}
	}
	data class TooLarge(@get:kotlin.jvm.JvmName("get_0-kotlin") val _0: rust2.std.USize) : MuxCodecAacAdtsError() {
		companion object {}
	}
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
enum class MuxContainerTsStatsClass(internal val value: Int) {
	AUDIO(1),
	VIDEO(2),
	DATA(0);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsClass
	}
}
enum class MoqTokioQuicCongestionControl(internal val value: Int) {
	BBR(0),
	CUBIC(1),
	UNLIMITED(2);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioQuicCongestionControl
	}
}
enum class MoqTokioAcceptFailure(internal val value: Int) {
	CONNECTION(0),
	EXHAUSTED(1),
	UNKNOWN(2);
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun asStr(): BorrowedStr
	companion object {
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<moq.MoqTokioAcceptFailure>
		@kotlin.jvm.JvmStatic fun classify(err: moq.IoErrorRef): moq.MoqTokioAcceptFailure
	}
}
enum class MoqTokioRedirect(internal val value: Int) {
	FOLLOW(0),
	SAME_HOST(1),
	IGNORE(2);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioRedirect
	}
}
sealed class KuicRate {
	data object Unlimited : KuicRate()
	data class BytesPerSecond(@get:kotlin.jvm.JvmName("get_0-kotlin") val _0: rust2.std.NonZeroU64) : KuicRate() {
		companion object {}
	}
	fun debug(): kotlin.String
}
sealed class MoqTokioConnectError {
	data object EmptyAddresses : MoqTokioConnectError()
	data class UnsupportedScheme(val _0: rust2.std.Str) : MoqTokioConnectError()
	data object MissingHost : MoqTokioConnectError()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
sealed class RustlsProtocolVersion {
	data object SsLv2 : RustlsProtocolVersion()
	data object SsLv3 : RustlsProtocolVersion()
	data object TlSv10 : RustlsProtocolVersion()
	data object TlSv11 : RustlsProtocolVersion()
	data object TlSv12 : RustlsProtocolVersion()
	data object TlSv13 : RustlsProtocolVersion()
	data object DtlSv10 : RustlsProtocolVersion()
	data object DtlSv12 : RustlsProtocolVersion()
	data object DtlSv13 : RustlsProtocolVersion()
	data class Unknown(@get:kotlin.jvm.JvmName("get_0") val _0: kotlin.UShort) : RustlsProtocolVersion() {
		companion object {}
	}
	fun debug(): kotlin.String
	fun toArray(): ArrayU8x2
	fun asStr(): BorrowedStr?
}
enum class RustlsClientTls12Resumption(internal val value: Int) {
	DISABLED(0),
	SESSION_ID_ONLY(1),
	SESSION_ID_OR_TICKETS(2);
	fun debug(): kotlin.String
	companion object {}
}
enum class KuicSockDemuxDiscard(internal val value: Int) {
	STUN(0),
	UNKNOWN(1),
	UNCLAIMED(2),
	OVERFLOW(3);
	fun debug(): kotlin.String
	fun asStr(): BorrowedStr
	companion object {
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<moq.KuicSockDemuxDiscard>
	}
}
enum class KuicSockUdpEcnCodepoint(internal val value: Int) {
	ECT0(2),
	ECT1(1),
	CE(3);
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("fromBits") fun fromBits(x: kotlin.UByte): moq.KuicSockUdpEcnCodepoint?
	}
}
enum class Level(internal val value: Int) : rust2.std.Keyable {
	ERROR(0),
	WARN(1),
	INFO(2),
	DEBUG(3),
	TRACE(4);
	final override fun toString(): kotlin.String
	fun partialCompareTo(other: moq.Level): kotlin.Int?
	@rust2.std.RuntimeApi override fun __keySnapshot(): rust2.std.KeySnapshot
	companion object {}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ParkRef {
	fun clone(): Park
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ParkRefMut : ParkRef {
	fun hold(cx: rust2.std.Waker): moq.BorrowedWaiter
}
class BorrowedPark internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedParkMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class Park internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ParkRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Park
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(waiter: moq.Waiter): moq.Park
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface WaiterRef {
	fun clone(): Waiter
	fun isNoop(): kotlin.Boolean
	fun register(list: moq.WaiterListRefMut)
	fun waker(): rust2.std.Waker
	fun context(): rust2.std.Waker
	fun batch(poll: () -> rust2.std.Str): rust2.std.Str
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface WaiterRefMut : WaiterRef {}
class BorrowedWaiter internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedWaiterMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class Waiter internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, WaiterRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(waker: rust2.std.Waker): moq.Waiter
		@kotlin.jvm.JvmStatic fun noop(): moq.Waiter
		@kotlin.jvm.JvmStatic suspend fun pollFuture(future: suspend () -> kotlin.Unit)
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface WaiterListRef {
	fun isEmpty(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface WaiterListRefMut : WaiterListRef {
	fun register(waiter: moq.WaiterRef)
	fun take(): moq.WaiterList
	fun wake()
}
class BorrowedWaiterList internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedWaiterListMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class WaiterList internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, WaiterListRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.WaiterList
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.WaiterList
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DecodeErrorRef {
	fun clone(): DecodeError
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DecodeErrorRefMut : DecodeErrorRef {}
class BorrowedDecodeError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<DecodeError>(ptr, len, node, epoch), DecodeErrorRef {
	override fun toString(): kotlin.String
}
class BorrowedDecodeErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<DecodeError>(ptr, len, node, epoch), DecodeErrorRefMut {
	override fun toString(): kotlin.String
}
class DecodeError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, DecodeErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DriverRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DriverRefMut : DriverRef {
	@kotlin.jvm.JvmName("poll-kotlin") @kotlin.jvm.Throws(ErrorException::class) fun poll(now: moq.ClockInstant, waiter: moq.WaiterRef): moq.ClockInstant?
	@kotlin.jvm.JvmName("poll") @kotlin.jvm.Throws(ErrorException::class) fun `poll-java`(_0: moq.ClockInstant?, _1: moq.WaiterRef): moq.ClockInstant?
}
class BorrowedDriver internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedDriverMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class Driver internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, DriverRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface IdentityRef {
	fun clone(): Identity
	fun asStr(): BorrowedStr
	fun isMinted(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface IdentityRefMut : IdentityRef {}
class BorrowedIdentity internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<Identity>(ptr, len, node, epoch), IdentityRef {
	override fun toString(): kotlin.String
}
class BorrowedIdentityMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<Identity>(ptr, len, node, epoch), IdentityRefMut {
	override fun toString(): kotlin.String
}
class Identity internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, IdentityRefMut, kotlin.Comparable<Identity> {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.Identity): kotlin.Int?
	override fun compareTo(other: moq.Identity): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic fun random(): moq.Identity
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PathRef {
	fun clone(): Path
	fun hasPrefix(prefix: moq.PathRef): kotlin.Boolean
	fun stripPrefix(prefix: moq.PathRef): moq.Path?
	@kotlin.jvm.JvmName("head-kotlin") fun head(n: rust2.std.USize): moq.Path?
	@kotlin.jvm.JvmName("head") fun `head-java`(_0: rust2.std.USize?): moq.Path?
	fun asStr(): BorrowedStr
	fun isEmpty(): kotlin.Boolean
	@kotlin.jvm.JvmName("len-kotlin") fun len(): rust2.std.USize
	@kotlin.jvm.JvmName("len") fun `len-java`(): rust2.std.USize?
	@kotlin.jvm.Throws(PathErrorException::class) fun join(other: moq.PathRef): moq.Path
	@kotlin.jvm.Throws(PathErrorException::class) fun resolve(rel: moq.PathRelativeRef): moq.Path
	fun tryResolve(rel: moq.PathRelativeRef): moq.Path?
	fun relative(base: moq.PathRef): moq.PathRelative?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PathRefMut : PathRef {}
class BorrowedPath internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<Path>(ptr, len, node, epoch), PathRef {
	override fun toString(): kotlin.String
}
class BorrowedPathMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<Path>(ptr, len, node, epoch), PathRefMut {
	override fun toString(): kotlin.String
}
class Path internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, PathRefMut, kotlin.Comparable<Path> {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.Path): kotlin.Int?
	override fun compareTo(other: moq.Path): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Path
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(PathErrorException::class) fun new(s: rust2.std.Str): moq.Path
		@kotlin.jvm.JvmStatic fun fromStatic(s: rust2.std.StaticStr): moq.Path
		@kotlin.jvm.JvmStatic fun empty(): moq.Path
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PrefixRef {
	fun clone(): Prefix
	fun asStr(): BorrowedStr
	fun isEmpty(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PrefixRefMut : PrefixRef {}
class BorrowedPrefix internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<Prefix>(ptr, len, node, epoch), PrefixRef {
	override fun toString(): kotlin.String
}
class BorrowedPrefixMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<Prefix>(ptr, len, node, epoch), PrefixRefMut {
	override fun toString(): kotlin.String
}
class Prefix internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, PrefixRefMut, kotlin.Comparable<Prefix> {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.Prefix): kotlin.Int?
	override fun compareTo(other: moq.Prefix): kotlin.Int
	fun matches(path: rust2.std.Str): kotlin.Boolean
	fun overlaps(path: rust2.std.Str): kotlin.Boolean
	@kotlin.jvm.Throws(InvalidPrefixException::class) fun rooted(root: rust2.std.Str): moq.Prefix
	fun rebase(root: rust2.std.Str): moq.Prefix?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Prefix
		@kotlin.jvm.JvmStatic fun all(): moq.Prefix
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PrefixesRef {
	fun clone(): Prefixes
	fun covers(other: moq.PrefixesRef): kotlin.Boolean
	fun intersect(other: moq.PrefixesRef): moq.Prefixes
	fun iter(): kotlin.collections.List<moq.Prefix>
	@kotlin.jvm.JvmName("len-kotlin") fun len(): rust2.std.USize
	@kotlin.jvm.JvmName("len") fun `len-java`(): rust2.std.USize?
	fun isEmpty(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PrefixesRefMut : PrefixesRef {
	fun insert(prefix: moq.Prefix): kotlin.Boolean
}
class BorrowedPrefixes internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedPrefixesMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class Prefixes internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, PrefixesRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun matches(path: rust2.std.Str): kotlin.Boolean
	fun overlaps(path: rust2.std.Str): kotlin.Boolean
	fun rebase(root: rust2.std.Str): moq.Prefixes
	@kotlin.jvm.Throws(InvalidPrefixException::class) fun rooted(root: rust2.std.Str): moq.Prefixes
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Prefixes
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.Prefixes
		@kotlin.jvm.JvmStatic fun all(): moq.Prefixes
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ServerRef {
	fun clone(): Server
	@kotlin.jvm.JvmName("deadline-kotlin") fun deadline(arrived: moq.ClockInstant): moq.ClockInstant?
	@kotlin.jvm.JvmName("deadline") fun `deadline-java`(_0: moq.ClockInstant?): moq.ClockInstant?
	@kotlin.jvm.JvmName("acceptSession-kotlin") @kotlin.jvm.Throws(ErrorException::class) suspend fun acceptSession(now: moq.ClockInstant, session: moq.TransportMemorySession): kotlin.Pair<moq.Session, moq.Driver>
	@kotlin.jvm.JvmName("acceptSession") @kotlin.jvm.Throws(ErrorException::class) suspend fun `acceptSession-java`(_0: moq.ClockInstant?, _1: moq.TransportMemorySession): kotlin.Pair<moq.Session, moq.Driver>
	@kotlin.jvm.JvmName("handshakeSession-kotlin") @kotlin.jvm.Throws(ErrorException::class) suspend fun handshakeSession(now: moq.ClockInstant, session: moq.TransportMemorySession): moq.ServerHandshake
	@kotlin.jvm.JvmName("handshakeSession") @kotlin.jvm.Throws(ErrorException::class) suspend fun `handshakeSession-java`(_0: moq.ClockInstant?, _1: moq.TransportMemorySession): moq.ServerHandshake
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ServerRefMut : ServerRef {}
class BorrowedServer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedServerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class Server internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ServerRefMut {
	override fun close()
	fun withPublisherProducer(publish: moq.OriginProducerRef): moq.Server
	fun withPublisherConsumer(publish: moq.OriginConsumerRef): moq.Server
	fun withSubscriber(subscribe: moq.OriginProducer): moq.Server
	fun withAllocator(allocator: moq.BandwidthAllocator): moq.Server
	fun withStats(stats: moq.StatsSession): moq.Server
	fun withLimits(limits: moq.SessionLimits): moq.Server
	fun withVersions(versions: moq.Versions): moq.Server
	fun withImplementation(implementation: rust2.std.Str): moq.Server
	fun withTimeout(timeout: rust2.std.Duration?): moq.Server
	@kotlin.jvm.JvmName("withReceiveWindow-kotlin") fun withReceiveWindow(window: rust2.std.NonZeroU64): moq.Server
	@kotlin.jvm.JvmName("withCost-kotlin") fun withCost(cost: moq.OriginCost): moq.Server
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Server
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.Server
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SessionRef {
	fun clone(): Session
	fun version(): moq.Version
	suspend fun peerImplementation(): rust2.std.Str?
	fun sendBandwidth(): moq.BandwidthConsumer?
	fun allocator(): moq.BandwidthAllocator
	fun recvBandwidth(): moq.BandwidthConsumer?
	fun viewers(): moq.BandwidthViewers
	fun stats(): moq.SessionStats
	fun abort(err: moq.Error)
	suspend fun closed(): moq.Error
	@kotlin.jvm.Throws(ErrorException::class) fun goaway(goaway: moq.GoawayGoaway)
	fun draining(): moq.GoawayConsumer
	suspend fun idle()
	fun liveness(): moq.TransportLiveness?
	suspend fun livenessChanged(last: moq.TransportLiveness): moq.TransportLiveness?
	fun auth(): moq.AuthHandle
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface SessionRefMut : SessionRef {}
class BorrowedSession internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedSessionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class Session internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, SessionRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.Throws(ErrorException::class) suspend fun close_()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClientRef {
	fun clone(): Client
	fun url(): moq.BorrowedUrl?
	@kotlin.jvm.JvmName("connectSession-kotlin") @kotlin.jvm.Throws(ErrorException::class) suspend fun connectSession(now: moq.ClockInstant, session: moq.TransportMemorySession): kotlin.Pair<moq.Session, moq.Driver>
	@kotlin.jvm.JvmName("connectSession") @kotlin.jvm.Throws(ErrorException::class) suspend fun `connectSession-java`(_0: moq.ClockInstant?, _1: moq.TransportMemorySession): kotlin.Pair<moq.Session, moq.Driver>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClientRefMut : ClientRef {}
class BorrowedClient internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedClientMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class Client internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClientRefMut {
	override fun close()
	fun withPublisherProducer(publish: moq.OriginProducerRef): moq.Client
	fun withPublisherConsumer(publish: moq.OriginConsumerRef): moq.Client
	fun withSubscriber(subscribe: moq.OriginProducer): moq.Client
	fun withStats(stats: moq.StatsSession): moq.Client
	fun withLimits(limits: moq.SessionLimits): moq.Client
	fun withAllocator(allocator: moq.BandwidthAllocator): moq.Client
	fun withViewers(viewers: moq.BandwidthViewers): moq.Client
	fun withVersions(versions: moq.Versions): moq.Client
	fun withUrl(url: moq.Url): moq.Client
	fun withToken(token: moq.SetupToken): moq.Client
	fun withAuth(auth: moq.AuthHandle): moq.Client
	fun withImplementation(implementation: rust2.std.Str): moq.Client
	@kotlin.jvm.JvmName("withCost-kotlin") fun withCost(cost: moq.OriginCost): moq.Client
	@kotlin.jvm.JvmName("withPeerNode-kotlin") fun withPeerNode(node: rust2.std.NonZeroU64): moq.Client
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Client
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.Client
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ErrorRef {
	fun clone(): Error
	fun retry(): moq.Retry
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ErrorRefMut : ErrorRef {}
class BorrowedError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<Error>(ptr, len, node, epoch), ErrorRef {
	override fun toString(): kotlin.String
}
class BorrowedErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<Error>(ptr, len, node, epoch), ErrorRefMut {
	override fun toString(): kotlin.String
}
class Error internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun session(): moq.SessionError?
	fun stream(): moq.StreamError?
	companion object {
		@kotlin.jvm.JvmStatic fun fromTransportError(err: moq.Error): moq.Error
		@kotlin.jvm.JvmStatic fun fromTransportMemoryError(err: moq.TransportMemoryError): moq.Error
	}
}
class Version internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.Version
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun hasRequestPath(): kotlin.Boolean
	fun asStr(): BorrowedStr
	fun alpn(): BorrowedStr
	fun isLite(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<moq.Version>
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface VersionsRef {
	fun clone(): Versions
	fun alpns(): kotlin.collections.List<rust2.std.Str>
	fun filter(other: moq.VersionsRef): moq.Versions?
	fun select(version: moq.Version): moq.Version?
	fun contains(version: moq.Version): kotlin.Boolean
	fun iter(): kotlin.collections.List<moq.Version>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface VersionsRefMut : VersionsRef {}
class BorrowedVersions internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedVersionsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class Versions internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, VersionsRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Versions
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockClockRef {
	fun clone(): ClockClock
	@kotlin.jvm.JvmName("now-kotlin") fun now(): moq.ClockInstant
	@kotlin.jvm.JvmName("now") fun `now-java`(): moq.ClockInstant?
	@kotlin.jvm.JvmName("wall-kotlin") fun wall(): moq.ClockWall
	@kotlin.jvm.JvmName("wall") fun `wall-java`(): moq.ClockWall?
	fun suspended(): rust2.std.Duration
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockClockRefMut : ClockClockRef {}
class BorrowedClockClock internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedClockClockMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class ClockClock internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClockClockRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic fun current(): moq.ClockClock
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockDeadlineRef {
	@kotlin.jvm.JvmName("deadline") fun deadline(): moq.ClockInstant?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockDeadlineRefMut : ClockDeadlineRef {
	@kotlin.jvm.JvmName("set") fun set(at: moq.ClockInstant?)
	suspend fun poll()
}
class BorrowedClockDeadline internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedClockDeadlineMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class ClockDeadline internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClockDeadlineRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(deadlines: moq.ClockDeadlinesRef): moq.ClockDeadline
		@kotlin.jvm.JvmStatic fun after(deadlines: moq.ClockDeadlinesRef, duration: rust2.std.Duration): moq.ClockDeadline
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockDeadlinesRef {
	fun clone(): ClockDeadlines
	@kotlin.jvm.JvmName("advance-kotlin") fun advance(now: moq.ClockInstant)
	@kotlin.jvm.JvmName("advance") fun `advance-java`(_0: moq.ClockInstant?)
	@kotlin.jvm.JvmName("park") fun park(waiter: moq.WaiterRef): moq.ClockInstant?
	@kotlin.jvm.JvmName("next") fun next(): moq.ClockInstant?
	@kotlin.jvm.JvmName("now-kotlin") fun now(): moq.ClockInstant
	@kotlin.jvm.JvmName("now") fun `now-java`(): moq.ClockInstant?
	fun enter(): moq.ClockEntered
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockDeadlinesRefMut : ClockDeadlinesRef {}
class BorrowedClockDeadlines internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedClockDeadlinesMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class ClockDeadlines internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClockDeadlinesRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") fun new(now: moq.ClockInstant): moq.ClockDeadlines
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockEnteredRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockEnteredRefMut : ClockEnteredRef {}
class BorrowedClockEntered internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedClockEnteredMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class ClockEntered internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClockEnteredRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockManualRef {
	fun clone(): ClockManual
	@kotlin.jvm.JvmName("now-kotlin") fun now(): moq.ClockInstant
	@kotlin.jvm.JvmName("now") fun `now-java`(): moq.ClockInstant?
	@kotlin.jvm.JvmName("wall-kotlin") fun wall(): moq.ClockWall
	@kotlin.jvm.JvmName("wall") fun `wall-java`(): moq.ClockWall?
	fun suspended(): rust2.std.Duration
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockManualRefMut : ClockManualRef {
	fun advance(duration: rust2.std.Duration)
	@kotlin.jvm.JvmName("stepWall-kotlin") fun stepWall(wall: moq.ClockWall)
	@kotlin.jvm.JvmName("stepWall") fun `stepWall-java`(_0: moq.ClockWall?)
	fun setDrift(ppm: kotlin.Int)
	fun suspend(duration: rust2.std.Duration)
}
class BorrowedClockManual internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedClockManualMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class ClockManual internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClockManualRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.ClockManual
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getWALLSTART-kotlin") val WALLSTART: moq.ClockWall
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.ClockManual
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockRngRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockRngRefMut : ClockRngRef {}
class BorrowedClockRng internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedClockRngMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class ClockRng internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClockRngRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockIntervalRef {
	fun period(): rust2.std.Duration
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ClockIntervalRefMut : ClockIntervalRef {
	@kotlin.jvm.JvmName("tick-kotlin") suspend fun tick(): moq.ClockInstant
	@kotlin.jvm.JvmName("tick") suspend fun `tick-java`(): moq.ClockInstant?
	fun setMissedTickBehavior(missed: moq.ClockMissedTickBehavior)
}
class BorrowedClockInterval internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedClockIntervalMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class ClockInterval internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ClockIntervalRefMut {
	override fun close()
}
class ClockWallMap internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.ClockWallMap
	@kotlin.jvm.JvmName("sample-kotlin") fun sample(now: moq.ClockInstant, wall: moq.ClockWall)
	@kotlin.jvm.JvmName("map-kotlin") fun map(at: moq.ClockWall): moq.ClockInstant?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.ClockWallMap
		@kotlin.jvm.JvmStatic val TOLERANCE: rust2.std.Duration
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CoopBudgetRef {
	fun clone(): CoopBudget
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CoopBudgetRefMut : CoopBudgetRef {
	suspend fun pollYield()
}
class BorrowedCoopBudget internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedCoopBudgetMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class CoopBudget internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, CoopBudgetRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(passes: kotlin.UInt): moq.CoopBudget
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogRef {
	fun clone(): HangCatalog
	val videoGet: moq.BorrowedHangCatalogVideo
	val audioGet: moq.BorrowedHangCatalogAudio
	val syncGet: moq.HangCatalogTimeline
	val textGet: moq.BorrowedHangCatalogText
	val jsonGet: moq.BorrowedHangCatalogJson
	val binaryGet: moq.BorrowedHangCatalogBinary
	val skippedGet: moq.BorrowedHangCatalogSkipped
	@kotlin.jvm.Throws(HangErrorException::class) fun checkRenditions()
	fun withoutExt(): moq.HangCatalog
	@kotlin.jvm.Throws(HangErrorException::class) fun toJson(): rust2.std.Str
	@kotlin.jvm.Throws(HangErrorException::class) fun toVec(): rust2.std.Bytes
	@kotlin.jvm.Throws(HangErrorException::class) fun toWriter(writer: rust2.std.Bytes)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogRefMut : HangCatalogRef {
	fun videoSet(value: moq.HangCatalogVideo)
	fun audioSet(value: moq.HangCatalogAudio)
	fun syncSet(value: moq.HangCatalogTimeline)
	fun textSet(value: moq.HangCatalogText)
	fun jsonSet(value: moq.HangCatalogJson)
	fun binarySet(value: moq.HangCatalogBinary)
	fun statsSet(value: moq.HangCatalogStats?)
	fun echoSet(value: moq.HangCatalogEcho?)
	fun includeSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogInclude>>)
	fun skippedSet(value: moq.HangCatalogSkipped)
}
class BorrowedHangCatalog internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalog internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val statsGet: moq.HangCatalogStats?
	val echoGet: moq.HangCatalogEcho?
	val includeGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogInclude>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalog
		@kotlin.jvm.JvmStatic val DEFAULTNAME: rust2.std.Str
		@kotlin.jvm.JvmStatic fun defaultTrackInfo(): moq.TrackInfo
		@kotlin.jvm.JvmStatic fun defaultSubscription(): moq.TrackSubscription
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun fromSlice(v: rust2.std.Bytes): moq.HangCatalog
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun fromReader(reader: rust2.std.Bytes): moq.HangCatalog
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalog_ExtraRef {
	fun clone(): HangCatalog_Extra
	val videoGet: moq.BorrowedHangCatalogVideo
	val audioGet: moq.BorrowedHangCatalogAudio
	val syncGet: moq.HangCatalogTimeline
	val textGet: moq.BorrowedHangCatalogText
	val jsonGet: moq.BorrowedHangCatalogJson
	val binaryGet: moq.BorrowedHangCatalogBinary
	val extGet: moq.BorrowedHangCatalog_Extra_
	val skippedGet: moq.BorrowedHangCatalogSkipped
	@kotlin.jvm.Throws(HangErrorException::class) fun checkRenditions()
	fun withoutExt(): moq.HangCatalog
	@kotlin.jvm.Throws(HangErrorException::class) fun toJson(): rust2.std.Str
	@kotlin.jvm.Throws(HangErrorException::class) fun toVec(): rust2.std.Bytes
	@kotlin.jvm.Throws(HangErrorException::class) fun toWriter(writer: rust2.std.Bytes)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalog_ExtraRefMut : HangCatalog_ExtraRef {
	fun videoSet(value: moq.HangCatalogVideo)
	fun audioSet(value: moq.HangCatalogAudio)
	fun syncSet(value: moq.HangCatalogTimeline)
	fun textSet(value: moq.HangCatalogText)
	fun jsonSet(value: moq.HangCatalogJson)
	fun binarySet(value: moq.HangCatalogBinary)
	fun statsSet(value: moq.HangCatalogStats?)
	fun echoSet(value: moq.HangCatalogEcho?)
	fun includeSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogInclude>>)
	fun extSet(value: moq.HangCatalog_Extra_)
	fun skippedSet(value: moq.HangCatalogSkipped)
}
class BorrowedHangCatalog_Extra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalog_ExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalog_Extra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalog_ExtraRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val statsGet: moq.HangCatalogStats?
	val echoGet: moq.HangCatalogEcho?
	val includeGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogInclude>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalog_Extra
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun fromSlice(v: rust2.std.Bytes): moq.HangCatalog_Extra
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun fromReader(reader: rust2.std.Bytes): moq.HangCatalog_Extra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogExtRef {
	fun clone(): HangCatalogExt
	val videoGet: moq.BorrowedHangCatalogVideo
	val audioGet: moq.BorrowedHangCatalogAudio
	val syncGet: moq.HangCatalogTimeline
	val textGet: moq.BorrowedHangCatalogText
	val jsonGet: moq.BorrowedHangCatalogJson
	val binaryGet: moq.BorrowedHangCatalogBinary
	val extGet: moq.BorrowedMuxContainerTsExt
	val skippedGet: moq.BorrowedHangCatalogSkipped
	@kotlin.jvm.Throws(HangErrorException::class) fun checkRenditions()
	fun withoutExt(): moq.HangCatalog
	@kotlin.jvm.Throws(HangErrorException::class) fun toJson(): rust2.std.Str
	@kotlin.jvm.Throws(HangErrorException::class) fun toVec(): rust2.std.Bytes
	@kotlin.jvm.Throws(HangErrorException::class) fun toWriter(writer: rust2.std.Bytes)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogExtRefMut : HangCatalogExtRef {
	fun videoSet(value: moq.HangCatalogVideo)
	fun audioSet(value: moq.HangCatalogAudio)
	fun syncSet(value: moq.HangCatalogTimeline)
	fun textSet(value: moq.HangCatalogText)
	fun jsonSet(value: moq.HangCatalogJson)
	fun binarySet(value: moq.HangCatalogBinary)
	fun statsSet(value: moq.HangCatalogStats?)
	fun echoSet(value: moq.HangCatalogEcho?)
	fun includeSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogInclude>>)
	fun extSet(value: moq.MuxContainerTsExt)
	fun skippedSet(value: moq.HangCatalogSkipped)
}
class BorrowedHangCatalogExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogExtRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val statsGet: moq.HangCatalogStats?
	val echoGet: moq.HangCatalogEcho?
	val includeGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogInclude>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogExt
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun fromSlice(v: rust2.std.Bytes): moq.HangCatalogExt
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun fromReader(reader: rust2.std.Bytes): moq.HangCatalogExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangErrorRef {
	fun clone(): HangError
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangErrorRefMut : HangErrorRef {}
class BorrowedHangError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<HangError>(ptr, len, node, epoch), HangErrorRef {
	override fun toString(): kotlin.String
}
class BorrowedHangErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<HangError>(ptr, len, node, epoch), HangErrorRefMut {
	override fun toString(): kotlin.String
}
class HangError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxClockRef {
	fun clone(): MuxClock
	fun now(): moq.Timestamp
	@kotlin.jvm.JvmName("capture-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun capture(at: moq.ClockInstant): moq.Timestamp
	@kotlin.jvm.JvmName("capture") @kotlin.jvm.Throws(MuxErrorException::class) fun `capture-java`(_0: moq.ClockInstant?): moq.Timestamp
	@kotlin.jvm.JvmName("timescale-kotlin") fun timescale(): moq.Timescale
	@kotlin.jvm.JvmName("timescale") fun `timescale-java`(): moq.Timescale?
	fun wall(): moq.HangCatalogClock?
	@kotlin.jvm.JvmName("wallClock-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun wallClock(pts: moq.Timestamp): moq.ClockWall
	@kotlin.jvm.JvmName("wallClock") @kotlin.jvm.Throws(MuxErrorException::class) fun `wallClock-java`(_0: moq.Timestamp): moq.ClockWall?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxClockRefMut : MuxClockRef {}
class BorrowedMuxClock internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxClockMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxClock internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxClockRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxClock
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getTIMESCALE-kotlin") val TIMESCALE: moq.Timescale
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.MuxClock
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("at-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun at(epoch: moq.ClockInstant, wall: moq.ClockWall): moq.MuxClock
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxIngestRef {
	fun clone(): MuxIngest
	val maxAgeGet: rust2.std.Duration?
	val bandwidthGet: moq.BorrowedBandwidthAllocator
	val lingerGet: rust2.std.Duration
	fun catalog(): moq.MuxCatalogConfig
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxIngestRefMut : MuxIngestRef {
	fun maxAgeSet(value: rust2.std.Duration?)
	fun bandwidthSet(value: moq.BandwidthAllocator)
	fun lingerSet(value: rust2.std.Duration)
	fun rateSet(value: moq.BandwidthLimit?)
}
class BorrowedMuxIngest internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxIngestMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxIngest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxIngestRefMut {
	override fun close()
	fun debug(): kotlin.String
	val rateGet: moq.BandwidthLimit?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxIngest
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxLingerUnitRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxLingerUnitRefMut : MuxLingerUnitRef {}
class BorrowedMuxLingerUnit internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxLingerUnitMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxLingerUnit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxLingerUnitRefMut {
	override fun close()
	suspend fun wait_()
	companion object {
		@kotlin.jvm.JvmStatic val DEFAULT: rust2.std.Duration
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcasts: kotlin.collections.List<moq.BroadcastProducer>, duration: rust2.std.Duration): moq.MuxLingerUnit
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxPacerRef {
	@kotlin.jvm.JvmName("due") fun due(ts: moq.Timestamp): moq.ClockInstant?
	fun slack(): rust2.std.Duration
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxPacerRefMut : MuxPacerRef {
	@kotlin.jvm.JvmName("pace-kotlin") fun pace(ts: moq.Timestamp, now: moq.ClockInstant): moq.ClockInstant
	@kotlin.jvm.JvmName("pace") fun `pace-java`(_0: moq.Timestamp, _1: moq.ClockInstant?): moq.ClockInstant?
	@kotlin.jvm.JvmName("hurry-kotlin") fun hurry(ts: moq.Timestamp, now: moq.ClockInstant): moq.ClockInstant
	@kotlin.jvm.JvmName("hurry") fun `hurry-java`(_0: moq.Timestamp, _1: moq.ClockInstant?): moq.ClockInstant?
}
class BorrowedMuxPacer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxPacerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxPacer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxPacerRefMut {
	override fun close()
	fun withLead(lead: rust2.std.Duration): moq.MuxPacer
	fun withDelay(delay: rust2.std.Duration): moq.MuxPacer
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxPacer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxBindingRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun broadcast(): moq.BroadcastConsumer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxBindingRefMut : MuxBindingRef {}
class BorrowedMuxBinding internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxBindingMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxBinding internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxBindingRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastConsumer): moq.MuxBinding
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSourceRef {
	fun clone(): MuxSource
	fun stats(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangEchoRendition>>
	fun broadcast(): moq.BroadcastConsumer
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun catalogExtra(format: moq.MuxCatalogCatalogFormat): moq.MuxCatalogConsumerExtra
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun catalogExt(format: moq.MuxCatalogCatalogFormat): moq.MuxCatalogConsumerExt
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun catalogUnit(format: moq.MuxCatalogCatalogFormat): moq.MuxCatalogConsumer
	fun resolveReference(rel: moq.PathRelative?): moq.Path?
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun resolve(rel: moq.PathRelative?): moq.BroadcastConsumer
	@kotlin.jvm.Throws(MuxErrorException::class) fun bind(rel: moq.PathRelative?): moq.MuxBinding
	@kotlin.jvm.Throws(MuxErrorException::class) fun follow(rel: moq.PathRelative?): moq.MuxFollowIdentities
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSourceRefMut : MuxSourceRef {}
class BorrowedMuxSource internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxSourceMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxSource internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxSourceRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun subscribeTrack(rel: moq.PathRelative?, name: rust2.std.Str): moq.TrackSubscriber
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(origin: moq.OriginConsumer, broadcast: moq.BroadcastConsumer): moq.MuxSource
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxErrorRef {
	fun clone(): MuxError
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxErrorRefMut : MuxErrorRef {}
class BorrowedMuxError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<MuxError>(ptr, len, node, epoch), MuxErrorRef {
	override fun toString(): kotlin.String
}
class BorrowedMuxErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<MuxError>(ptr, len, node, epoch), MuxErrorRefMut {
	override fun toString(): kotlin.String
}
class MuxError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
class TokioDuration internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, kotlin.Comparable<TokioDuration> {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.TokioDuration
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.TokioDuration): kotlin.Int?
	override fun compareTo(other: moq.TokioDuration): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioDuration
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioBackoffRef {
	fun clone(): TokioBackoff
	val initialGet: moq.TokioDuration?
	@get:kotlin.jvm.JvmName("getMultiplierGet") val multiplierGet: kotlin.UInt
	val maxGet: moq.MoqTokioCliBound?
	val healthyGet: moq.TokioDuration?
	val timeoutGet: moq.MoqTokioCliBound?
	fun initial(): rust2.std.Duration
	fun max(): rust2.std.Duration?
	fun timeout(): rust2.std.Duration?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioBackoffRefMut : TokioBackoffRef {
	fun initialSet(value: moq.TokioDuration?)
	@kotlin.jvm.JvmName("multiplierSet") fun multiplierSet(value: kotlin.UInt)
	fun maxSet(value: moq.MoqTokioCliBound?)
	fun healthySet(value: moq.TokioDuration?)
	fun timeoutSet(value: moq.MoqTokioCliBound?)
}
class BorrowedTokioBackoff internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioBackoffMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioBackoff internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioBackoffRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioBackoff
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioClientRef {
	fun clone(): TokioClient
	fun connect(addrs: moq.MoqTokioAddrs): moq.TokioConnecting
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioClientRefMut : TokioClientRef {}
class BorrowedTokioClient internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioClientMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioClient internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioClientRefMut {
	override fun close()
	fun withPublisherProducer(publish: moq.OriginProducerRef): moq.TokioClient
	fun withPublisherConsumer(publish: moq.OriginConsumerRef): moq.TokioClient
	fun withSubscriber(subscribe: moq.OriginProducer): moq.TokioClient
	fun withLimits(limits: moq.SessionLimits): moq.TokioClient
	fun withStats(stats: moq.StatsSession): moq.TokioClient
	@kotlin.jvm.JvmName("withCost-kotlin") fun withCost(cost: moq.OriginCost): moq.TokioClient
	@kotlin.jvm.JvmName("withPeerNode-kotlin") fun withPeerNode(node: rust2.std.NonZeroU64): moq.TokioClient
	fun withToken(token: moq.SetupToken): moq.TokioClient
	fun withTokens(tokens: kotlin.collections.List<moq.AuthToken>): moq.TokioClient
	fun withDials(dials: moq.ReconnectDialsError): moq.TokioClient
	fun withReconnect(reconnect: kotlin.Boolean): moq.TokioClient
	fun withRestart(restart: moq.TokioRestart): moq.TokioClient
	suspend fun close_()
	fun publish(origin: moq.OriginConsumer): moq.TokioConnecting?
	fun consume(origin: moq.OriginProducer): moq.TokioConnecting?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(TokioErrorException::class) fun new(config: moq.TokioClientConfig): moq.TokioClient
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioConnectingRef {
	fun clone(): TokioConnecting
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun pollEstablished(): moq.TokioConnection
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun close_()
	fun monitor(): moq.TokioConnectionMonitor
	fun allocator(): moq.BandwidthAllocator
	fun sendBandwidth(): moq.BandwidthConsumer
	fun recvBandwidth(): moq.BandwidthConsumer
	fun viewers(): moq.BandwidthViewers
	fun tokens(): moq.AuthTokens
	fun auth(): moq.AuthHandle
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioConnectingRefMut : TokioConnectingRef {}
class BorrowedTokioConnecting internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioConnectingMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioConnecting internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioConnectingRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioConnectionRef {
	fun clone(): TokioConnection
	fun abort(err: moq.Error)
	fun hold(): moq.MoqTokioHold
	fun connected(): kotlin.Boolean
	@kotlin.jvm.JvmName("connects") fun connects(): kotlin.ULong
	fun version(): moq.Version?
	fun transport(): moq.TokioTransport?
	fun draining(): moq.GoawayConsumer?
	fun sendBandwidth(): moq.BandwidthConsumer
	fun allocator(): moq.BandwidthAllocator
	fun recvBandwidth(): moq.BandwidthConsumer
	fun viewers(): moq.BandwidthViewers
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun closed()
	fun auth(): moq.AuthHandle
	fun tokens(): moq.AuthTokens
	fun monitor(): moq.TokioConnectionMonitor
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioConnectionRefMut : TokioConnectionRef {}
class BorrowedTokioConnection internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioConnectionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioConnection internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioConnectionRefMut {
	override fun close()
	fun debug(): kotlin.String
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun close_()
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun drain(timeout: rust2.std.Duration)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioErrorRef {
	fun clone(): TokioError
	fun connectError(): moq.TokioConnectError?
	fun isAuth(): kotlin.Boolean
	@kotlin.jvm.JvmName("status") fun status(): kotlin.UShort?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioErrorRefMut : TokioErrorRef {}
class BorrowedTokioError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<TokioError>(ptr, len, node, epoch), TokioErrorRef {
	override fun toString(): kotlin.String
}
class BorrowedTokioErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<TokioError>(ptr, len, node, epoch), TokioErrorRefMut {
	override fun toString(): kotlin.String
}
class TokioError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioLogRef {
	fun clone(): TokioLog
	val levelGet: moq.Level
	fun level(): moq.Level?
	@kotlin.jvm.Throws(TokioErrorException::class) fun init()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioLogRefMut : TokioLogRef {
	fun levelSet(value: moq.Level)
}
class BorrowedTokioLog internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioLogMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioLog internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioLogRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioLog
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(level: moq.Level): moq.TokioLog
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioServerRef {
	fun tlsAcceptor(): moq.MoqTokioTcpTlsAcceptor?
	fun certificates(): moq.TokioTlsCertificates
	fun acceptHealth(): kotlin.collections.List<moq.MoqTokioAcceptHealth>
	fun localAddr(): rust2.std.SocketAddr?
	fun websocketLocalAddr(): rust2.std.SocketAddr?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioServerRefMut : TokioServerRef {}
class BorrowedTokioServer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioServerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioServer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioServerRefMut {
	override fun close()
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun servePublish(origin: moq.OriginConsumer)
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun bind(): moq.TokioServerListener
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun listen(): moq.TokioServerListener
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(TokioErrorException::class) fun new(config: moq.TokioServerConfig): moq.TokioServer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthWatchRef {
	fun peek(): moq.AuthGrant?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthWatchRefMut : AuthWatchRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun changed(): moq.AuthGrant?
}
class BorrowedAuthWatch internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedAuthWatchMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class AuthWatch internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AuthWatchRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthRequestsRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthRequestsRefMut : AuthRequestsRef {
	suspend fun next(): moq.AuthRequest?
}
class BorrowedAuthRequests internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedAuthRequestsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class AuthRequests internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AuthRequestsRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.AuthRequest>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthRequestRef {
	fun token(): BorrowedBytes
	suspend fun closed(): moq.Error
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthRequestRefMut : AuthRequestRef {}
class BorrowedAuthRequest internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedAuthRequestMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class AuthRequest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AuthRequestRefMut {
	override fun close()
	fun accept(grant: moq.AuthGrant): moq.AuthIssued
	fun reject(code: moq.SessionError, reason: rust2.std.Str)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthIssuedRef {
	fun update(grant: moq.AuthGrant)
	suspend fun closed(): moq.Error
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthIssuedRefMut : AuthIssuedRef {}
class BorrowedAuthIssued internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedAuthIssuedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class AuthIssued internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AuthIssuedRefMut {
	override fun close()
	fun revoke(code: moq.SessionError, reason: rust2.std.Str)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthGrantRef {
	fun clone(): AuthGrant
	val publishGet: moq.BorrowedPrefixes
	val subscribeGet: moq.BorrowedPrefixes
	@get:kotlin.jvm.JvmName("getExpiresGet") val expiresGet: moq.ClockWall?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthGrantRefMut : AuthGrantRef {
	fun publishSet(value: moq.Prefixes)
	fun subscribeSet(value: moq.Prefixes)
	@kotlin.jvm.JvmName("expiresSet") fun expiresSet(value: moq.ClockWall?)
}
class BorrowedAuthGrant internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedAuthGrantMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class AuthGrant internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AuthGrantRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.AuthGrant
		@kotlin.jvm.JvmStatic fun all(): moq.AuthGrant
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthHandleRef {
	fun clone(): AuthHandle
	fun grant(): moq.AuthWatch
	@kotlin.jvm.Throws(ErrorException::class) fun add(token: rust2.std.Bytes): moq.AuthCredential
	fun authorize(grant: moq.AuthGrantRef)
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthHandleRefMut : AuthHandleRef {}
class BorrowedAuthHandle internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedAuthHandleMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class AuthHandle internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AuthHandleRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.AuthHandle
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.AuthHandle
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthCredentialRef {
	fun clone(): AuthCredential
	fun grant(): moq.AuthWatch
	suspend fun closed(): moq.Error
	@kotlin.jvm.Throws(ErrorException::class) suspend fun answered()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthCredentialRefMut : AuthCredentialRef {}
class BorrowedAuthCredential internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedAuthCredentialMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class AuthCredential internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AuthCredentialRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthTokenRef {
	fun clone(): AuthToken
	fun asStr(): BorrowedStr
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthTokenRefMut : AuthTokenRef {}
class BorrowedAuthToken internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedAuthTokenMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class AuthToken internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AuthTokenRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthTokensRef {
	fun clone(): AuthTokens
	fun handle_(): moq.AuthHandle
	fun set(tokens: kotlin.collections.List<moq.AuthToken>)
	@kotlin.jvm.Throws(ErrorException::class) suspend fun answered()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AuthTokensRefMut : AuthTokensRef {}
class BorrowedAuthTokens internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedAuthTokensMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class AuthTokens internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AuthTokensRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(tokens: kotlin.collections.List<moq.AuthToken>): moq.AuthTokens
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GoawayGoawayRef {
	fun clone(): GoawayGoaway
	fun uri(): BorrowedStr
	fun timeout(): rust2.std.Duration?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GoawayGoawayRefMut : GoawayGoawayRef {}
class BorrowedGoawayGoaway internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedGoawayGoawayMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class GoawayGoaway internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, GoawayGoawayRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun withTimeout(timeout: rust2.std.Duration?): moq.GoawayGoaway
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.GoawayGoaway
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.GoawayGoaway
		@kotlin.jvm.JvmStatic fun redirect(uri: rust2.std.Str): moq.GoawayGoaway
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GoawayConsumerRef {
	fun clone(): GoawayConsumer
	@kotlin.jvm.Throws(ErrorException::class) suspend fun poll(): moq.GoawayGoaway
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GoawayConsumerRefMut : GoawayConsumerRef {}
class BorrowedGoawayConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedGoawayConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class GoawayConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, GoawayConsumerRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PathRelativeRef {
	fun clone(): PathRelative
	fun asStr(): BorrowedStr
	fun isEmpty(): kotlin.Boolean
	@kotlin.jvm.JvmName("len-kotlin") fun len(): rust2.std.USize
	@kotlin.jvm.JvmName("len") fun `len-java`(): rust2.std.USize?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface PathRelativeRefMut : PathRelativeRef {}
class BorrowedPathRelative internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<PathRelative>(ptr, len, node, epoch), PathRelativeRef {
	override fun toString(): kotlin.String
}
class BorrowedPathRelativeMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<PathRelative>(ptr, len, node, epoch), PathRelativeRefMut {
	override fun toString(): kotlin.String
}
class PathRelative internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, PathRelativeRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.PathRelative
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(PathErrorException::class) fun new(s: rust2.std.Str): moq.PathRelative
		@kotlin.jvm.JvmStatic fun empty(): moq.PathRelative
	}
}
class ReconnectBackoff internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.ReconnectBackoff
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val initialGet: rust2.std.Duration
	fun initialSet(value: rust2.std.Duration)
	@get:kotlin.jvm.JvmName("getMultiplierGet") val multiplierGet: kotlin.UInt
	@kotlin.jvm.JvmName("multiplierSet") fun multiplierSet(value: kotlin.UInt)
	val maxGet: rust2.std.Duration?
	fun maxSet(value: rust2.std.Duration?)
	val healthyGet: rust2.std.Duration
	fun healthySet(value: rust2.std.Duration)
	val timeoutGet: rust2.std.Duration?
	fun timeoutSet(value: rust2.std.Duration?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.ReconnectBackoff
	}
}
class ReconnectHandover internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.ReconnectHandover
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val redirectGet: moq.ReconnectRedirect
	fun redirectSet(value: moq.ReconnectRedirect)
	val handoverGet: rust2.std.Duration
	fun handoverSet(value: rust2.std.Duration)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.ReconnectHandover
	}
}
class ReconnectConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.ReconnectConfig
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val backoffGet: moq.ReconnectBackoff
	fun backoffSet(value: moq.ReconnectBackoff)
	val goawayGet: moq.ReconnectHandover
	fun goawaySet(value: moq.ReconnectHandover)
	val restartGet: moq.TokioRestart
	fun restartSet(value: moq.TokioRestart)
	val timeoutGet: rust2.std.Duration?
	fun timeoutSet(value: rust2.std.Duration?)
	val onceGet: kotlin.Boolean
	fun onceSet(value: kotlin.Boolean)
	val pinnedGet: kotlin.Boolean
	fun pinnedSet(value: kotlin.Boolean)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.ReconnectConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ReconnectDialErrorRef {
	fun url(): moq.BorrowedUrl
	fun failure(): moq.BorrowedTokioError?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ReconnectDialErrorRefMut : ReconnectDialErrorRef {}
class BorrowedReconnectDialError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedReconnectDialErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class ReconnectDialError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ReconnectDialErrorRefMut {
	override fun close()
	fun debug(): kotlin.String
	fun present(tokens: kotlin.collections.List<moq.AuthToken>)
	fun fail(err: moq.TokioError)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ReconnectDialsErrorRef {
	fun clone(): ReconnectDialsError
	suspend fun next(): moq.ReconnectDialError?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ReconnectDialsErrorRefMut : ReconnectDialsErrorRef {}
class BorrowedReconnectDialsError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedReconnectDialsErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class ReconnectDialsError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ReconnectDialsErrorRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.ReconnectDialError>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.ReconnectDialsError
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.ReconnectDialsError
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ServerHandshakeRef {
	fun path(): BorrowedStr
	fun role(): moq.SetupRole?
	@kotlin.jvm.JvmName("peerNode") fun peerNode(): rust2.std.NonZeroU64?
	fun peerImplementation(): BorrowedStr?
	fun auth(): moq.AuthHandle
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface ServerHandshakeRefMut : ServerHandshakeRef {
	fun requests(): moq.AuthRequests
	suspend fun expired()
}
class BorrowedServerHandshake internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedServerHandshakeMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class ServerHandshake internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, ServerHandshakeRefMut {
	override fun close()
	fun token(): moq.SetupToken?
	fun withPublisherProducer(publish: moq.OriginProducerRef): moq.ServerHandshake
	fun withPublisherConsumer(publish: moq.OriginConsumerRef): moq.ServerHandshake
	fun withSubscriber(subscribe: moq.OriginProducer): moq.ServerHandshake
	@kotlin.jvm.JvmName("withPeerNode-kotlin") fun withPeerNode(node: rust2.std.NonZeroU64): moq.ServerHandshake
	fun withStats(stats: moq.StatsSession): moq.ServerHandshake
	fun withLimits(limits: moq.SessionLimits): moq.ServerHandshake
	@kotlin.jvm.JvmName("withCost-kotlin") fun withCost(cost: moq.OriginCost): moq.ServerHandshake
	@kotlin.jvm.JvmName("withReceiveWindow-kotlin") fun withReceiveWindow(window: rust2.std.NonZeroU64): moq.ServerHandshake
	@kotlin.jvm.Throws(ErrorException::class) suspend fun ok(): kotlin.Pair<moq.Session, moq.Driver>
	fun close_(err: moq.Error)
}
class SessionStats internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.SessionStats
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val rttGet: rust2.std.Duration?
	fun rttSet(value: rust2.std.Duration?)
	@get:kotlin.jvm.JvmName("getEstimatedSendRateGet") val estimatedSendRateGet: moq.BandwidthRate?
	@kotlin.jvm.JvmName("estimatedSendRateSet") fun estimatedSendRateSet(value: moq.BandwidthRate?)
	@get:kotlin.jvm.JvmName("getBytesSentGet") val bytesSentGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bytesSentSet") fun bytesSentSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getBytesReceivedGet") val bytesReceivedGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bytesReceivedSet") fun bytesReceivedSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getBytesLostGet") val bytesLostGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bytesLostSet") fun bytesLostSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getPacketsSentGet") val packetsSentGet: kotlin.ULong?
	@kotlin.jvm.JvmName("packetsSentSet") fun packetsSentSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getPacketsReceivedGet") val packetsReceivedGet: kotlin.ULong?
	@kotlin.jvm.JvmName("packetsReceivedSet") fun packetsReceivedSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getPacketsLostGet") val packetsLostGet: kotlin.ULong?
	@kotlin.jvm.JvmName("packetsLostSet") fun packetsLostSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getStreamsEvictedGet") val streamsEvictedGet: kotlin.ULong?
	@kotlin.jvm.JvmName("streamsEvictedSet") fun streamsEvictedSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getCreditStallsGet") val creditStallsGet: kotlin.ULong?
	@kotlin.jvm.JvmName("creditStallsSet") fun creditStallsSet(value: kotlin.ULong?)
	val creditStalledGet: rust2.std.Duration?
	fun creditStalledSet(value: rust2.std.Duration?)
	val ageGet: rust2.std.Duration?
	fun ageSet(value: rust2.std.Duration?)
	@get:kotlin.jvm.JvmName("getDatagramsUnroutedGet") val datagramsUnroutedGet: kotlin.ULong?
	@kotlin.jvm.JvmName("datagramsUnroutedSet") fun datagramsUnroutedSet(value: kotlin.ULong?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.SessionStats
	}
}
class SessionLimits internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.SessionLimits
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getAnnouncesGet-kotlin") val announcesGet: rust2.std.USize
	@kotlin.jvm.JvmName("announcesSet-kotlin") fun announcesSet(value: rust2.std.USize)
	@get:kotlin.jvm.JvmName("getLiveEdgesGet") val liveEdgesGet: kotlin.ULong?
	@kotlin.jvm.JvmName("liveEdgesSet") fun liveEdgesSet(value: kotlin.ULong?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.SessionLimits
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsTierRef {
	fun clone(): StatsTier
	fun label(): moq.BorrowedPath
	fun asStr(): BorrowedStr
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsTierRefMut : StatsTierRef {}
class BorrowedStatsTier internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<StatsTier>(ptr, len, node, epoch), StatsTierRef {
	override fun toString(): kotlin.String
}
class BorrowedStatsTierMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<StatsTier>(ptr, len, node, epoch), StatsTierRefMut {
	override fun toString(): kotlin.String
}
class StatsTier internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsTierRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsTier
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(label: moq.Path): moq.StatsTier
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsSnapshotRef {
	fun clone(): StatsSnapshot
	fun control(): kotlin.collections.List<kotlin.Triple<moq.StatsTier, moq.StatsMessage, moq.StatsTotals>>
	fun traffic(): kotlin.collections.List<kotlin.Triple<moq.StatsTier, moq.StatsRole, moq.StatsTraffic>>
	fun sessions(): kotlin.collections.List<kotlin.Pair<moq.StatsTier, moq.StatsPresence>>
	fun activity(): kotlin.collections.List<kotlin.Pair<moq.StatsTier, moq.StatsActivity>>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsSnapshotRefMut : StatsSnapshotRef {}
class BorrowedStatsSnapshot internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedStatsSnapshotMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class StatsSnapshot internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsSnapshotRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsSnapshot
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsReportRef {
	fun clone(): StatsReport
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsReportRefMut : StatsReportRef {
	fun trafficSet(value: kotlin.collections.List<moq.StatsTrafficEntry>)
	fun sessionsSet(value: kotlin.collections.List<moq.StatsSessionEntry>)
}
class BorrowedStatsReport internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedStatsReportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class StatsReport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsReportRefMut {
	override fun close()
	fun debug(): kotlin.String
	val trafficGet: kotlin.collections.List<moq.StatsTrafficEntry>
	val sessionsGet: kotlin.collections.List<moq.StatsSessionEntry>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsReport
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsTrafficEntryRef {
	fun clone(): StatsTrafficEntry
	val pathGet: moq.BorrowedPath
	val tierGet: moq.BorrowedStatsTier
	val publisherGet: moq.StatsTraffic
	val subscriberGet: moq.StatsTraffic
	val announcedGet: moq.StatsAnnounced
	val closedGet: kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsTrafficEntryRefMut : StatsTrafficEntryRef {
	fun pathSet(value: moq.Path)
	fun tierSet(value: moq.StatsTier)
	fun publisherSet(value: moq.StatsTraffic)
	fun subscriberSet(value: moq.StatsTraffic)
	fun announcedSet(value: moq.StatsAnnounced)
	fun closedSet(value: kotlin.Boolean)
}
class BorrowedStatsTrafficEntry internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedStatsTrafficEntryMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class StatsTrafficEntry internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsTrafficEntryRefMut {
	override fun close()
	fun debug(): kotlin.String
}
class StatsAnnounced internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.StatsAnnounced
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getPublisherGet") val publisherGet: moq.ClockWall?
	@kotlin.jvm.JvmName("publisherSet") fun publisherSet(value: moq.ClockWall?)
	@get:kotlin.jvm.JvmName("getSubscriberGet") val subscriberGet: moq.ClockWall?
	@kotlin.jvm.JvmName("subscriberSet") fun subscriberSet(value: moq.ClockWall?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsAnnounced
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsSessionEntryRef {
	fun clone(): StatsSessionEntry
	val tierGet: moq.BorrowedStatsTier
	val rootGet: moq.BorrowedPath
	val labelGet: moq.BorrowedPath
	val presenceGet: moq.StatsPresence
	val closedGet: kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsSessionEntryRefMut : StatsSessionEntryRef {
	fun tierSet(value: moq.StatsTier)
	fun rootSet(value: moq.Path)
	fun labelSet(value: moq.Path)
	fun presenceSet(value: moq.StatsPresence)
	fun closedSet(value: kotlin.Boolean)
}
class BorrowedStatsSessionEntry internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedStatsSessionEntryMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class StatsSessionEntry internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsSessionEntryRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsConfigRef {
	fun clone(): StatsConfig
	val excludeGet: moq.BorrowedPrefixes
	val excludeRootedGet: moq.BorrowedPrefixes
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsConfigRefMut : StatsConfigRef {
	fun excludeSet(value: moq.Prefixes)
	fun excludeRootedSet(value: moq.Prefixes)
}
class BorrowedStatsConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedStatsConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class StatsConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	fun withExclude(prefix: moq.Prefix): moq.StatsConfig
	fun withExcludeRooted(prefix: moq.Prefix): moq.StatsConfig
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsConfig
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.StatsConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsRegistryRef {
	fun clone(): StatsRegistry
	fun isEnabled(): kotlin.Boolean
	fun tier(tier: moq.StatsTier): moq.StatsHandle
	fun snapshot(): moq.StatsSnapshot
	@kotlin.jvm.JvmName("report-kotlin") fun report(report: moq.StatsReportRefMut, now: moq.ClockInstant)
	@kotlin.jvm.JvmName("report") fun `report-java`(_0: moq.StatsReportRefMut, _1: moq.ClockInstant?)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsRegistryRefMut : StatsRegistryRef {}
class BorrowedStatsRegistry internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedStatsRegistryMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class StatsRegistry internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsRegistryRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsRegistry
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(config: moq.StatsConfig): moq.StatsRegistry
		@kotlin.jvm.JvmStatic fun disabled(): moq.StatsRegistry
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsHandleRef {
	fun clone(): StatsHandle
	fun refuse(refusal: moq.StatsRefusal)
	fun session(session: moq.StatsSessionInfo): moq.StatsSession
	fun request(request: moq.StatsSessionInfo): moq.StatsSession
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsHandleRefMut : StatsHandleRef {}
class BorrowedStatsHandle internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedStatsHandleMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class StatsHandle internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsHandleRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsHandle
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsRefusalRef {
	fun clone(): StatsRefusal
	val labelGet: moq.BorrowedPath
	val reasonGet: moq.StatsRefusalKind
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsRefusalRefMut : StatsRefusalRef {
	fun labelSet(value: moq.Path)
	fun reasonSet(value: moq.StatsRefusalKind)
}
class BorrowedStatsRefusal internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedStatsRefusalMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class StatsRefusal internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsRefusalRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(label: moq.Path, reason: moq.StatsRefusalKind): moq.StatsRefusal
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsSessionInfoRef {
	fun clone(): StatsSessionInfo
	val labelGet: moq.BorrowedPath
	val rootGet: moq.BorrowedPath
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsSessionInfoRefMut : StatsSessionInfoRef {
	fun labelSet(value: moq.Path)
	fun rootSet(value: moq.Path)
}
class BorrowedStatsSessionInfo internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedStatsSessionInfoMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class StatsSessionInfo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsSessionInfoRefMut {
	override fun close()
	fun debug(): kotlin.String
	fun withRoot(root: moq.Path): moq.StatsSessionInfo
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(label: moq.Path): moq.StatsSessionInfo
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsWireRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsWireRefMut : StatsWireRef {}
class BorrowedStatsWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedStatsWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class StatsWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsWireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsSessionRef {
	fun clone(): StatsSession
	fun wire(counters: moq.TransportWire): moq.StatsWire
	fun retag(tier: moq.StatsTier, label: moq.Path)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsSessionRefMut : StatsSessionRef {}
class BorrowedStatsSession internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedStatsSessionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class StatsSession internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsSessionRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsSession
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsBillRef {
	fun clone(): StatsBill
	@kotlin.jvm.JvmName("deliver") fun deliver(bytes: kotlin.ULong)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface StatsBillRefMut : StatsBillRef {}
class BorrowedStatsBill internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedStatsBillMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class StatsBill internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, StatsBillRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsBill
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TransportWireRef {
	fun clone(): TransportWire
	@kotlin.jvm.JvmName("sentBytes") fun sentBytes(): kotlin.ULong
	@kotlin.jvm.JvmName("receivedBytes") fun receivedBytes(): kotlin.ULong
	@kotlin.jvm.JvmName("setSentBytes") fun setSentBytes(total: kotlin.ULong)
	@kotlin.jvm.JvmName("setReceivedBytes") fun setReceivedBytes(total: kotlin.ULong)
	@kotlin.jvm.JvmName("lostBytes") fun lostBytes(): kotlin.ULong
	@kotlin.jvm.JvmName("setLostBytes") fun setLostBytes(total: kotlin.ULong)
	fun cwndBlocked(): rust2.std.Duration
	fun pacingBlocked(): rust2.std.Duration
	fun setCongestionBlocked(cwnd: rust2.std.Duration, pacing: rust2.std.Duration)
	@kotlin.jvm.JvmName("creditStalls") fun creditStalls(): kotlin.ULong
	fun creditStalled(): rust2.std.Duration
	@kotlin.jvm.JvmName("setCreditStalls") fun setCreditStalls(stalls: kotlin.ULong, stalled: rust2.std.Duration)
	fun creditHeldReaders(): rust2.std.Duration
	fun creditHeldEvicted(): rust2.std.Duration
	fun setCreditHeld(readers: rust2.std.Duration, evicted: rust2.std.Duration)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TransportWireRefMut : TransportWireRef {}
class BorrowedTransportWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTransportWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TransportWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TransportWireRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TransportWire
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.TransportWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TransportProbeRef {
	fun clone(): TransportProbe
	@kotlin.jvm.JvmName("target-kotlin") fun target(): moq.BandwidthRate
	@kotlin.jvm.JvmName("target") fun `target-java`(): moq.BandwidthRate?
	@kotlin.jvm.JvmName("setTarget-kotlin") fun setTarget(rate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("setTarget") fun `setTarget-java`(_0: moq.BandwidthRate?)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TransportProbeRefMut : TransportProbeRef {}
class BorrowedTransportProbe internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTransportProbeMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TransportProbe internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TransportProbeRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TransportProbe
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.TransportProbe
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthLimitRef {
	fun clone(): BandwidthLimit
	fun set(cap: moq.BandwidthCap?)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthLimitRefMut : BandwidthLimitRef {
	fun get(): moq.BandwidthCap?
	suspend fun changed(): moq.BandwidthCap?
}
class BorrowedBandwidthLimit internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBandwidthLimitMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BandwidthLimit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BandwidthLimitRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.BandwidthLimit
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(cap: moq.BandwidthCap?): moq.BandwidthLimit
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthDemandRef {
	fun clone(): BandwidthDemand
	fun wanted(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthDemandRefMut : BandwidthDemandRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun wantedChanged(): kotlin.Boolean
}
class BorrowedBandwidthDemand internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBandwidthDemandMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BandwidthDemand internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BandwidthDemandRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthReservationRef {
	@kotlin.jvm.JvmName("rate") fun rate(): moq.BandwidthRate?
	fun consume(): moq.BandwidthConsumer
	@kotlin.jvm.JvmName("update-kotlin") fun update(max: moq.BandwidthRate)
	@kotlin.jvm.JvmName("update") fun `update-java`(_0: moq.BandwidthRate?)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthReservationRefMut : BandwidthReservationRef {}
class BorrowedBandwidthReservation internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBandwidthReservationMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BandwidthReservation internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BandwidthReservationRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthViewerRef {
	@kotlin.jvm.JvmName("rate") fun rate(): moq.BandwidthRate?
	fun consume(): moq.BandwidthConsumer
	@kotlin.jvm.JvmName("update-kotlin") @kotlin.jvm.Throws(ErrorException::class) fun update(max: moq.BandwidthRate)
	@kotlin.jvm.JvmName("update") @kotlin.jvm.Throws(ErrorException::class) fun `update-java`(_0: moq.BandwidthRate?)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthViewerRefMut : BandwidthViewerRef {}
class BorrowedBandwidthViewer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBandwidthViewerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BandwidthViewer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BandwidthViewerRefMut {
	override fun close()
}
class BandwidthCap internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.BandwidthCap
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getRateGet-kotlin") val rateGet: moq.BandwidthRate
	@kotlin.jvm.JvmName("rateSet-kotlin") fun rateSet(value: moq.BandwidthRate)
	val burstGet: rust2.std.Duration
	fun burstSet(value: rust2.std.Duration)
	fun withBurst(burst: rust2.std.Duration): moq.BandwidthCap
	companion object {
		@kotlin.jvm.JvmStatic val DEFAULTBURST: rust2.std.Duration
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") fun new(rate: moq.BandwidthRate): moq.BandwidthCap
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthProducerRef {
	fun clone(): BandwidthProducer
	@kotlin.jvm.JvmName("set") @kotlin.jvm.Throws(ErrorException::class) fun set(bitrate: moq.BandwidthRate?)
	fun consume(): moq.BandwidthConsumer
	fun weak(): moq.BandwidthWeak
	fun demand(): moq.BandwidthDemand
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthProducerRefMut : BandwidthProducerRef {}
class BorrowedBandwidthProducer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBandwidthProducerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BandwidthProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BandwidthProducerRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.BandwidthProducer
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.BandwidthProducer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthWeakRef {
	fun clone(): BandwidthWeak
	fun consume(): moq.BandwidthConsumer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthWeakRefMut : BandwidthWeakRef {}
class BorrowedBandwidthWeak internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBandwidthWeakMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BandwidthWeak internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BandwidthWeakRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthAllocatorRef {
	fun clone(): BandwidthAllocator
	@kotlin.jvm.JvmName("setTarget") fun setTarget(target: moq.BandwidthRate?)
	@kotlin.jvm.JvmName("reserve-kotlin") fun reserve(track: moq.TrackDemandRef, max: moq.BandwidthRate): moq.BandwidthReservation
	@kotlin.jvm.JvmName("reserve") fun `reserve-java`(_0: moq.TrackDemandRef, _1: moq.BandwidthRate?): moq.BandwidthReservation
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthAllocatorRefMut : BandwidthAllocatorRef {}
class BorrowedBandwidthAllocator internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBandwidthAllocatorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BandwidthAllocator internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BandwidthAllocatorRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.BandwidthAllocator
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(estimate: moq.BandwidthConsumer): moq.BandwidthAllocator
		@kotlin.jvm.JvmStatic fun unlimited(): moq.BandwidthAllocator
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthViewersRef {
	fun clone(): BandwidthViewers
	@kotlin.jvm.JvmName("watch-kotlin") @kotlin.jvm.Throws(ErrorException::class) fun watch(max: moq.BandwidthRate): moq.BandwidthViewer
	@kotlin.jvm.JvmName("watch") @kotlin.jvm.Throws(ErrorException::class) fun `watch-java`(_0: moq.BandwidthRate?): moq.BandwidthViewer
	@kotlin.jvm.JvmName("setTarget") @kotlin.jvm.Throws(ErrorException::class) fun setTarget(target: moq.BandwidthRate?)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthViewersRefMut : BandwidthViewersRef {}
class BorrowedBandwidthViewers internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBandwidthViewersMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BandwidthViewers internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BandwidthViewersRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.BandwidthViewers
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getMAXTARGET-kotlin") val MAXTARGET: moq.BandwidthRate
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(estimate: moq.BandwidthWeak): moq.BandwidthViewers
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthConsumerRef {
	fun clone(): BandwidthConsumer
	@kotlin.jvm.JvmName("peek") fun peek(): moq.BandwidthRate?
	fun probed(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BandwidthConsumerRefMut : BandwidthConsumerRef {
	@kotlin.jvm.JvmName("changed") @kotlin.jvm.Throws(ErrorException::class) suspend fun changed(): moq.BandwidthRate?
}
class BorrowedBandwidthConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBandwidthConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BandwidthConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BandwidthConsumerRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastDatagramRequestsRef {
	fun clone(): BroadcastDatagramRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastDatagramRequestsRefMut : BroadcastDatagramRequestsRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun requested(): moq.DatagramRequest
}
class BorrowedBroadcastDatagramRequests internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBroadcastDatagramRequestsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BroadcastDatagramRequests internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BroadcastDatagramRequestsRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastConsumerRef {
	fun clone(): BroadcastConsumer
	@kotlin.jvm.Throws(ErrorException::class) fun tracks(): moq.BroadcastTracks
	fun info(): moq.BorrowedBroadcastInfo
	fun isClosed(): kotlin.Boolean
	suspend fun closed()
	fun isClone(other: moq.BroadcastConsumerRef): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastConsumerRefMut : BroadcastConsumerRef {}
class BorrowedBroadcastConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBroadcastConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BroadcastConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BroadcastConsumerRefMut {
	override fun close()
	@kotlin.jvm.Throws(ErrorException::class) fun track(name: rust2.std.Str): moq.TrackConsumer
	@kotlin.jvm.Throws(ErrorException::class) fun meta(name: rust2.std.Str): moq.MetaConsumer
	@kotlin.jvm.Throws(ErrorException::class) fun datagrams(name: rust2.std.Str): moq.DatagramConsumer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastDemandRef {
	fun clone(): BroadcastDemand
	fun wanted(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastDemandRefMut : BroadcastDemandRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun wantedChanged(): kotlin.Boolean
}
class BorrowedBroadcastDemand internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBroadcastDemandMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BroadcastDemand internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BroadcastDemandRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastInfoRef {
	fun clone(): BroadcastInfo
	val poolGet: moq.BorrowedCachePool
	val cacheDurationGet: rust2.std.Duration?
	val pathGet: moq.BorrowedPath
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastInfoRefMut : BroadcastInfoRef {
	fun poolSet(value: moq.CachePool)
	fun cacheDurationSet(value: rust2.std.Duration?)
	fun pathSet(value: moq.Path)
	fun identitySet(value: moq.Identity?)
}
class BorrowedBroadcastInfo internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBroadcastInfoMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BroadcastInfo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BroadcastInfoRefMut {
	override fun close()
	fun debug(): kotlin.String
	val identityGet: moq.Identity?
	fun produce(): moq.BroadcastProducer
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.BroadcastInfo
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.BroadcastInfo
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastProducerRef {
	fun clone(): BroadcastProducer
	fun info(): moq.BorrowedBroadcastInfo
	fun demand(): moq.BroadcastDemand
	fun requests(): moq.BroadcastRequests
	fun consume(): moq.BroadcastConsumer
	fun close_()
	fun isClone(other: moq.BroadcastProducerRef): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastProducerRefMut : BroadcastProducerRef {}
class BorrowedBroadcastProducer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBroadcastProducerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BroadcastProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BroadcastProducerRefMut {
	override fun close()
	fun createTrack(name: rust2.std.Str, info: moq.TrackInfo?): moq.TrackProducer?
	fun createDatagrams(name: rust2.std.Str, info: moq.DatagramInfo): moq.DatagramProducer?
	fun reserveTrack(name: rust2.std.Str): moq.TrackRequest?
	fun reserveUnlistedTrack(name: rust2.std.Str): moq.TrackRequest?
	fun uniqueTrack(suffix: rust2.std.Str, info: moq.TrackInfo?): moq.TrackProducer
	fun uniqueName(suffix: rust2.std.Str): rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(info: moq.BroadcastInfo): moq.BroadcastProducer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastRequestsRef {
	fun clone(): BroadcastRequests
	fun info(): moq.BorrowedBroadcastInfo
	fun consume(): moq.BroadcastConsumer
	fun datagrams(): moq.BroadcastDatagramRequests
	@kotlin.jvm.Throws(ErrorException::class) fun lister(): moq.BroadcastLister
	suspend fun closed()
	fun isClone(other: moq.BroadcastRequestsRef): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastRequestsRefMut : BroadcastRequestsRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun requestedTrack(): moq.TrackRequest
}
class BorrowedBroadcastRequests internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBroadcastRequestsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BroadcastRequests internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BroadcastRequestsRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastListerRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun pollWanted()
	@kotlin.jvm.Throws(ErrorException::class) suspend fun pollUnwanted()
	fun synced()
	fun clear()
	fun end()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastListerRefMut : BroadcastListerRef {}
class BorrowedBroadcastLister internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBroadcastListerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BroadcastLister internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BroadcastListerRefMut {
	override fun close()
	@kotlin.jvm.Throws(ErrorException::class) fun add(name: rust2.std.Str, info: moq.TrackInfo)
	@kotlin.jvm.Throws(ErrorException::class) fun remove(kind: moq.BroadcastKind, name: rust2.std.Str)
	@kotlin.jvm.Throws(ErrorException::class) fun finish(kind: moq.BroadcastKind, name: rust2.std.Str)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastTracksRef {
	fun broadcast(): moq.BorrowedBroadcastConsumer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastTracksRefMut : BroadcastTracksRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun next(): moq.BroadcastTracksEvent?
}
class BorrowedBroadcastTracks internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBroadcastTracksMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BroadcastTracks internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BroadcastTracksRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.BroadcastTracksEvent>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastTracksEventRef {
	fun clone(): BroadcastTracksEvent
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface BroadcastTracksEventRefMut : BroadcastTracksEventRef {}
class BorrowedBroadcastTracksEvent internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedBroadcastTracksEventMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BroadcastTracksEvent internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, BroadcastTracksEventRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CacheConfigRef {
	fun clone(): CacheConfig
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CacheConfigRefMut : CacheConfigRef {}
class BorrowedCacheConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedCacheConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class CacheConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, CacheConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("withCapacity") fun withCapacity(capacity: kotlin.ULong?): moq.CacheConfig
	fun withExpiry(expiry: rust2.std.Duration?): moq.CacheConfig
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.CacheConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CachePoolRef {
	fun clone(): CachePool
	@kotlin.jvm.JvmName("capacity") fun capacity(): kotlin.ULong?
	@kotlin.jvm.JvmName("used") fun used(): kotlin.ULong
	@kotlin.jvm.JvmName("pinned") fun pinned(): kotlin.ULong
	@kotlin.jvm.JvmName("resize") fun resize(capacity: kotlin.ULong?)
	fun expiry(): rust2.std.Duration?
	@kotlin.jvm.JvmName("poll-kotlin") fun poll(now: moq.ClockInstant, waiter: moq.WaiterRef): moq.ClockInstant?
	@kotlin.jvm.JvmName("poll") fun `poll-java`(_0: moq.ClockInstant?, _1: moq.WaiterRef): moq.ClockInstant?
	fun downgrade(): moq.CachePoolWeak
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CachePoolRefMut : CachePoolRef {}
class BorrowedCachePool internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedCachePoolMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class CachePool internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, CachePoolRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.CachePool
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(config: moq.CacheConfig): moq.CachePool
		@kotlin.jvm.JvmStatic fun unbounded(): moq.CachePool
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CachePoolWeakRef {
	fun clone(): CachePoolWeak
	fun upgrade(): moq.CachePool?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface CachePoolWeakRefMut : CachePoolWeakRef {}
class BorrowedCachePoolWeak internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedCachePoolWeakMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class CachePoolWeak internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, CachePoolWeakRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DatagramProducerRef {
	fun clone(): DatagramProducer
	fun name(): BorrowedStr
	fun info(): moq.DatagramInfo
	fun consume(): moq.DatagramConsumer
	fun priority(): kotlin.Byte?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DatagramProducerRefMut : DatagramProducerRef {
	@kotlin.jvm.Throws(ErrorException::class) fun write(datagram: moq.DatagramDatagram)
	suspend fun priorityChanged(): kotlin.Byte?
}
class BorrowedDatagramProducer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedDatagramProducerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class DatagramProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, DatagramProducerRefMut {
	override fun close()
	fun finish()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DatagramRequestRef {
	fun name(): BorrowedStr
	fun priority(): kotlin.Byte?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DatagramRequestRefMut : DatagramRequestRef {}
class BorrowedDatagramRequest internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedDatagramRequestMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class DatagramRequest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, DatagramRequestRefMut {
	override fun close()
	fun accept(info: moq.DatagramInfo): moq.DatagramProducer
	fun reject(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DatagramConsumerRef {
	fun clone(): DatagramConsumer
	fun name(): BorrowedStr
	@kotlin.jvm.Throws(ErrorException::class) suspend fun info(): moq.DatagramInfo
	fun priority(): kotlin.Byte
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface DatagramConsumerRefMut : DatagramConsumerRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun recv(): moq.DatagramDatagram?
	fun setPriority(priority: kotlin.Byte)
}
class BorrowedDatagramConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedDatagramConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class DatagramConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, DatagramConsumerRefMut {
	override fun close()
}
class DatagramInfo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.DatagramInfo
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getTimescaleGet") val timescaleGet: moq.Timescale?
	@kotlin.jvm.JvmName("timescaleSet") fun timescaleSet(value: moq.Timescale?)
	val priorityGet: kotlin.Byte
	fun prioritySet(value: kotlin.Byte)
	@kotlin.jvm.JvmName("withTimescale") fun withTimescale(timescale: moq.Timescale?): moq.DatagramInfo
	fun withPriority(priority: kotlin.Byte): moq.DatagramInfo
	@kotlin.jvm.Throws(ErrorException::class) fun rescale(timestamp: moq.Timestamp): moq.Timestamp
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.DatagramInfo
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface FrameProducerRef {
	fun group(): moq.BorrowedGroupProducer
	@kotlin.jvm.JvmName("remaining-kotlin") fun remaining(): rust2.std.USize
	@kotlin.jvm.JvmName("remaining") fun `remaining-java`(): rust2.std.USize?
	@get:kotlin.jvm.JvmName("getSizeGet") val sizeGet: kotlin.ULong
	val timestampGet: moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface FrameProducerRefMut : FrameProducerRef {}
class BorrowedFrameProducer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedFrameProducerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class FrameProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, FrameProducerRefMut {
	override fun close()
	@kotlin.jvm.Throws(ErrorException::class) fun write(chunk: rust2.std.Bytes)
	@kotlin.jvm.Throws(ErrorException::class) fun finish(): moq.GroupProducer
	fun abort()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface FrameConsumerRef {
	fun clone(): FrameConsumer
	@get:kotlin.jvm.JvmName("getSizeGet") val sizeGet: kotlin.ULong
	val timestampGet: moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface FrameConsumerRefMut : FrameConsumerRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun readChunk(): rust2.std.Bytes?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun readAll(): rust2.std.Bytes
}
class BorrowedFrameConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedFrameConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class FrameConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, FrameConsumerRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GroupProducerRef {
	@kotlin.jvm.JvmName("timescale") fun timescale(): moq.Timescale?
	suspend fun ready(frame: moq.FrameInfo)
	@kotlin.jvm.JvmName("frameCount-kotlin") fun frameCount(): rust2.std.USize
	@kotlin.jvm.JvmName("frameCount") fun `frameCount-java`(): rust2.std.USize?
	fun latest(): moq.Timestamp?
	fun consume(): moq.GroupConsumer
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun demand(): moq.GroupDemand
	@get:kotlin.jvm.JvmName("getStartGet") val startGet: kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GroupProducerRefMut : GroupProducerRef {
	@kotlin.jvm.Throws(ErrorException::class) fun writeFrame(frame: moq.FrameFrame)
}
class BorrowedGroupProducer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedGroupProducerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class GroupProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, GroupProducerRefMut {
	override fun close()
	@kotlin.jvm.Throws(ErrorException::class) fun createFrame(frame: moq.FrameInfo): moq.FrameProducer
	@kotlin.jvm.JvmName("finishAt") @kotlin.jvm.Throws(ErrorException::class) fun finishAt(end: kotlin.ULong): moq.GroupFinished
	@kotlin.jvm.Throws(ErrorException::class) fun finish(): moq.GroupFinished
	fun abort()
	fun skip()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GroupFinishedRef {
	@kotlin.jvm.JvmName("frameCount-kotlin") fun frameCount(): rust2.std.USize
	@kotlin.jvm.JvmName("frameCount") fun `frameCount-java`(): rust2.std.USize?
	fun consume(): moq.GroupConsumer
	@get:kotlin.jvm.JvmName("getStartGet") val startGet: kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GroupFinishedRefMut : GroupFinishedRef {}
class BorrowedGroupFinished internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedGroupFinishedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class GroupFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, GroupFinishedRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GroupDemandRef {
	fun clone(): GroupDemand
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
	fun wanted(): kotlin.Boolean
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GroupDemandRefMut : GroupDemandRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun wantedChanged(): kotlin.Boolean
}
class BorrowedGroupDemand internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedGroupDemandMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class GroupDemand internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, GroupDemandRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GroupConsumerRef {
	fun clone(): GroupConsumer
	@kotlin.jvm.JvmName("timescale") fun timescale(): moq.Timescale?
	@kotlin.jvm.JvmName("created-kotlin") fun created(): moq.ClockInstant
	@kotlin.jvm.JvmName("created") fun `created-java`(): moq.ClockInstant?
	@kotlin.jvm.JvmName("index") fun index(): kotlin.ULong
	@kotlin.jvm.JvmName("frameCount-kotlin") fun frameCount(): rust2.std.USize
	@kotlin.jvm.JvmName("frameCount") fun `frameCount-java`(): rust2.std.USize?
	@kotlin.jvm.JvmName("end") fun end(): kotlin.ULong?
	@get:kotlin.jvm.JvmName("getStartGet") val startGet: kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GroupConsumerRefMut : GroupConsumerRef {
	@kotlin.jvm.JvmName("skipTo") fun skipTo(index: kotlin.ULong)
	@kotlin.jvm.Throws(ErrorException::class) suspend fun nextFrame(): moq.FrameConsumer?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun readFrame(): moq.FrameFrame?
	@kotlin.jvm.JvmName("finished") @kotlin.jvm.Throws(ErrorException::class) suspend fun finished(): kotlin.ULong
}
class BorrowedGroupConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedGroupConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class GroupConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, GroupConsumerRefMut {
	override fun close()
	fun withRange(frames: moq.BoundsU64): moq.GroupConsumer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GroupFetchRef {
	fun clone(): GroupFetch
	val priorityGet: kotlin.Byte
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface GroupFetchRefMut : GroupFetchRef {
	fun prioritySet(value: kotlin.Byte)
}
class BorrowedGroupFetch internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedGroupFetchMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class GroupFetch internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, GroupFetchRefMut {
	override fun close()
	fun debug(): kotlin.String
	fun withPriority(priority: kotlin.Byte): moq.GroupFetch
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.GroupFetch
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MetaSubscriberRef {
	fun info(): moq.BorrowedTrackInfo
	fun name(): BorrowedStr
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun control(): moq.TrackControl
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MetaSubscriberRefMut : MetaSubscriberRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun recvGroup(): moq.MetaGroup?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun finished(): moq.TrackPosition
	@kotlin.jvm.Throws(ErrorException::class) fun update(subscription: moq.TrackSubscription)
}
class BorrowedMetaSubscriber internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMetaSubscriberMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MetaSubscriber internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MetaSubscriberRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MetaGroupRef {
	@kotlin.jvm.JvmName("index") fun index(): kotlin.ULong
	@get:kotlin.jvm.JvmName("getStartGet") val startGet: kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MetaGroupRefMut : MetaGroupRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun nextHeader(): moq.FrameInfo?
}
class BorrowedMetaGroup internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMetaGroupMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MetaGroup internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MetaGroupRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MetaConsumerRef {
	fun clone(): MetaConsumer
	fun name(): BorrowedStr
	fun broadcast(): moq.BorrowedBroadcastInfo
	@kotlin.jvm.Throws(ErrorException::class) suspend fun subscribe(subscription: moq.TrackSubscription?): moq.MetaSubscriber
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MetaConsumerRefMut : MetaConsumerRef {}
class BorrowedMetaConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMetaConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MetaConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MetaConsumerRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackFinishedRef {
	fun name(): BorrowedStr
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	fun requests(): moq.TrackRequests
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun consume(): moq.TrackConsumer
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackFinishedRefMut : TrackFinishedRef {}
class BorrowedTrackFinished internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackFinishedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackFinishedRefMut {
	override fun close()
	@kotlin.jvm.Throws(ErrorException::class) fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackRequestsRef {
	fun clone(): TrackRequests
	fun name(): BorrowedStr
	@kotlin.jvm.Throws(ErrorException::class) suspend fun requestedFill(): moq.TrackFillGroups
	fun demand(): moq.TrackDemand
	@kotlin.jvm.Throws(ErrorException::class) fun createGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun claimGroup(frame: moq.FrameFrame): moq.GroupProducer?
	@kotlin.jvm.Throws(ErrorException::class) fun createFrame(frame: moq.FrameInfo): moq.FrameProducer
	@kotlin.jvm.JvmName("hasGroup") fun hasGroup(start: kotlin.ULong): kotlin.Boolean
	fun dropGroups(groups: moq.RangeU64)
	fun skipGroups(groups: moq.RangeU64)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackRequestsRefMut : TrackRequestsRef {}
class BorrowedTrackRequests internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackRequestsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackRequests internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackRequestsRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackDemandRef {
	fun clone(): TrackDemand
	fun name(): BorrowedStr
	fun wanted(): kotlin.Boolean
	@kotlin.jvm.Throws(ErrorException::class) suspend fun refresh()
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackDemandRefMut : TrackDemandRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun wantedChanged(): kotlin.Boolean
}
class BorrowedTrackDemand internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackDemandMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackDemand internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackDemandRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackSubscriberRef {
	fun info(): moq.BorrowedTrackInfo
	fun name(): BorrowedStr
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun control(): moq.TrackControl
	fun isClone(other: moq.TrackSubscriberRef): kotlin.Boolean
	@kotlin.jvm.JvmName("floor") fun floor(): kotlin.ULong?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
	fun subscription(): moq.TrackSubscription
	@kotlin.jvm.Throws(ErrorException::class) suspend fun refresh()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackSubscriberRefMut : TrackSubscriberRef {
	fun bill(): moq.StatsBill
	@kotlin.jvm.Throws(ErrorException::class) suspend fun recvGroup(): moq.GroupConsumer?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun finished(): moq.TrackPosition
	@kotlin.jvm.Throws(ErrorException::class) fun update(subscription: moq.TrackSubscription)
	suspend fun largest(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun newestGroup(): moq.GroupConsumer?
}
class BorrowedTrackSubscriber internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackSubscriberMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackSubscriber internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackSubscriberRefMut {
	override fun close()
	fun ordered(): moq.TrackOrdered
	fun withRange(groups: moq.BoundsU64): moq.TrackSubscriber
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackOrderedRef {
	fun info(): moq.BorrowedTrackInfo
	fun name(): BorrowedStr
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun control(): moq.TrackControl
	@kotlin.jvm.Throws(ErrorException::class) suspend fun refresh()
	fun subscription(): moq.TrackSubscription
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
	fun isClone(other: moq.TrackOrderedRef): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackOrderedRefMut : TrackOrderedRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun nextGroup(): moq.GroupConsumer?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun nextItem(): moq.TrackItem?
	@kotlin.jvm.Throws(ErrorException::class) fun update(subscription: moq.TrackSubscription)
	@kotlin.jvm.Throws(ErrorException::class) suspend fun finished(): moq.TrackPosition
	suspend fun largest(): moq.TrackPosition?
}
class BorrowedTrackOrdered internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackOrderedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackOrdered internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackOrderedRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackItemRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackItemRefMut : TrackItemRef {}
class BorrowedTrackItem internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackItemMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackItem internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackItemRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackRequestRef {
	fun name(): BorrowedStr
	fun consume(): moq.TrackConsumer
	fun requests(): moq.TrackRequests
	fun demand(): moq.TrackDemand
	fun subscription(): moq.TrackSubscription?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackRequestRefMut : TrackRequestRef {
	suspend fun subscriptionChanged(): moq.TrackSubscription?
}
class BorrowedTrackRequest internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackRequestMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackRequest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackRequestRefMut {
	override fun close()
	fun accept(info: moq.TrackInfo?): moq.TrackProducer
	fun reject(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackInfoRef {
	fun clone(): TrackInfo
	@get:kotlin.jvm.JvmName("getTimescaleGet") val timescaleGet: moq.Timescale?
	val maxAgeGet: rust2.std.Duration?
	val priorityGet: kotlin.Byte
	val compressionGet: moq.TrackCompression
	val refreshGet: moq.TrackRefresh
	@kotlin.jvm.Throws(ErrorException::class) fun rescale(timestamp: moq.Timestamp): moq.Timestamp
	@kotlin.jvm.JvmName("rescaleIn") @kotlin.jvm.Throws(ErrorException::class) fun rescaleIn(timestamp: moq.Timestamp, key: kotlin.ULong): moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackInfoRefMut : TrackInfoRef {
	@kotlin.jvm.JvmName("timescaleSet") fun timescaleSet(value: moq.Timescale?)
	fun maxAgeSet(value: rust2.std.Duration?)
	fun prioritySet(value: kotlin.Byte)
	fun compressionSet(value: moq.TrackCompression)
	fun refreshSet(value: moq.TrackRefresh)
}
class BorrowedTrackInfo internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackInfoMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackInfo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackInfoRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("withTimescale") fun withTimescale(timescale: moq.Timescale?): moq.TrackInfo
	fun withMaxAge(maxAge: rust2.std.Duration?): moq.TrackInfo
	fun withPriority(priority: kotlin.Byte): moq.TrackInfo
	fun withCompression(compression: moq.TrackCompression): moq.TrackInfo
	fun withRefresh(refresh: moq.TrackRefresh): moq.TrackInfo
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TrackInfo
	}
}
class TrackRefresh internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TrackRefresh
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getRatioGet") val ratioGet: kotlin.UInt?
	@kotlin.jvm.JvmName("ratioSet") fun ratioSet(value: kotlin.UInt?)
	val intervalGet: rust2.std.Duration?
	fun intervalSet(value: rust2.std.Duration?)
	@kotlin.jvm.JvmName("withRatio") fun withRatio(ratio: kotlin.UInt?): moq.TrackRefresh
	fun withInterval(interval: rust2.std.Duration?): moq.TrackRefresh
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TrackRefresh
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackProducerRef {
	fun clone(): TrackProducer
	fun name(): BorrowedStr
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun demand(): moq.TrackDemand
	fun consume(): moq.TrackConsumer
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackProducerRefMut : TrackProducerRef {
	@kotlin.jvm.Throws(ErrorException::class) fun writeFrame(frame: moq.FrameFrame)
	@kotlin.jvm.Throws(ErrorException::class) fun finishAt(end: moq.TrackPosition)
	@kotlin.jvm.Throws(ErrorException::class) suspend fun subscriptionChanged(): moq.TrackSubscription?
}
class BorrowedTrackProducer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackProducerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackProducerRefMut {
	override fun close()
	@kotlin.jvm.Throws(ErrorException::class) fun finish(): moq.TrackFinished
	@kotlin.jvm.Throws(ErrorException::class) fun fail(err: moq.Error): moq.TrackFinished
	@kotlin.jvm.Throws(ErrorException::class) fun abort(err: moq.Error)
	fun abandon()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackAbortHandleRef {
	fun clone(): TrackAbortHandle
	fun isClosed(): kotlin.Boolean
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackAbortHandleRefMut : TrackAbortHandleRef {}
class BorrowedTrackAbortHandle internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackAbortHandleMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackAbortHandle internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackAbortHandleRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackConsumerRef {
	fun clone(): TrackConsumer
	fun name(): BorrowedStr
	fun broadcast(): moq.BorrowedBroadcastInfo
	@kotlin.jvm.Throws(ErrorException::class) suspend fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	@kotlin.jvm.JvmName("fetchGroup") @kotlin.jvm.Throws(ErrorException::class) suspend fun fetchGroup(key: kotlin.ULong, options: moq.GroupFetch?): moq.GroupConsumer
	@kotlin.jvm.Throws(ErrorException::class) suspend fun info(): moq.TrackInfo
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackConsumerRefMut : TrackConsumerRef {
	suspend fun largest(): moq.TrackPosition?
}
class BorrowedTrackConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackConsumerRefMut {
	override fun close()
	fun unmetered(): moq.TrackConsumer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackControlRef {
	fun clone(): TrackControl
	fun subscription(): moq.TrackSubscription
	@kotlin.jvm.Throws(ErrorException::class) fun update(subscription: moq.TrackSubscription)
	@kotlin.jvm.Throws(ErrorException::class) suspend fun refresh()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackControlRefMut : TrackControlRef {}
class BorrowedTrackControl internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackControlMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackControl internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackControlRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackSubscriptionRef {
	fun clone(): TrackSubscription
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackSubscriptionRefMut : TrackSubscriptionRef {
	fun rangesSet(value: kotlin.collections.List<moq.TrackRange>)
}
class BorrowedTrackSubscription internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackSubscriptionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackSubscription internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackSubscriptionRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val rangesGet: kotlin.collections.List<moq.TrackRange>
	fun withRanges(ranges: kotlin.collections.List<moq.TrackRange>): moq.TrackSubscription
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TrackSubscription
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackFillGroupsRef {
	fun clone(): TrackFillGroups
	fun start(): moq.TrackPosition
	@kotlin.jvm.JvmName("floor") fun floor(): kotlin.ULong
	fun isTimeStart(): kotlin.Boolean
	@kotlin.jvm.JvmName("frameStart") fun frameStart(key: kotlin.ULong): kotlin.ULong
	@kotlin.jvm.JvmName("end") fun end(): kotlin.ULong
	fun priority(): kotlin.Byte
	fun order(): moq.TrackOrder
	@kotlin.jvm.JvmName("accept") @kotlin.jvm.Throws(ErrorException::class) fun accept(key: kotlin.ULong, info: moq.TrackInfo?): moq.GroupProducer?
	fun dropGroups(groups: moq.RangeU64)
	fun refuseGroups(groups: moq.RangeU64, err: moq.Error)
	@kotlin.jvm.JvmName("isWanted") fun isWanted(key: kotlin.ULong): kotlin.Boolean
	@kotlin.jvm.JvmName("unwanted") suspend fun unwanted(key: kotlin.ULong)
	@kotlin.jvm.JvmName("wanted") fun wanted(): kotlin.ULong?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TrackFillGroupsRefMut : TrackFillGroupsRef {
	@kotlin.jvm.JvmName("wantedChanged") suspend fun wantedChanged(): kotlin.ULong?
}
class BorrowedTrackFillGroups internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTrackFillGroupsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TrackFillGroups internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TrackFillGroupsRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginFollowingRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginFollowingRefMut : OriginFollowingRef {
	@kotlin.jvm.Throws(ErrorException::class) suspend fun available(): moq.BroadcastConsumer?
}
class BorrowedOriginFollowing internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedOriginFollowingMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class OriginFollowing internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OriginFollowingRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginClaimRef {
	fun clone(): OriginClaim
	fun identity(): moq.Identity
	@kotlin.jvm.Throws(ErrorException::class) fun announce()
	fun withdraw()
	fun isAnnounced(): kotlin.Boolean
	@kotlin.jvm.JvmName("setCost-kotlin") @kotlin.jvm.Throws(ErrorException::class) fun setCost(cost: moq.OriginCost)
	@kotlin.jvm.JvmName("setCost") @kotlin.jvm.Throws(ErrorException::class) fun `setCost-java`(_0: moq.OriginCost?)
	@kotlin.jvm.Throws(ErrorException::class) fun setAuth(auth: moq.AuthCredential?)
	suspend fun requested(): moq.OriginRequest?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginClaimRefMut : OriginClaimRef {}
class BorrowedOriginClaim internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedOriginClaimMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class OriginClaim internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OriginClaimRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginConfigRef {
	fun clone(): OriginConfig
	@get:kotlin.jvm.JvmName("getMaxHopsGet-kotlin") val maxHopsGet: rust2.std.NonZeroUSize
	@kotlin.jvm.JvmName("getMaxHopsGet") fun `getMaxHopsGet-java`(): rust2.std.NonZeroUSize?
	val poolGet: moq.BorrowedCachePool
	val cacheDurationGet: rust2.std.Duration?
	val proxyGet: kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginConfigRefMut : OriginConfigRef {
	@kotlin.jvm.JvmName("maxHopsSet-kotlin") fun maxHopsSet(value: rust2.std.NonZeroUSize)
	@kotlin.jvm.JvmName("maxHopsSet") fun `maxHopsSet-java`(_0: rust2.std.NonZeroUSize?)
	fun poolSet(value: moq.CachePool)
	fun cacheDurationSet(value: rust2.std.Duration?)
	fun proxySet(value: kotlin.Boolean)
}
class BorrowedOriginConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedOriginConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class OriginConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OriginConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.OriginConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginConsumerRef {
	fun clone(): OriginConsumer
	@kotlin.jvm.JvmName("node-kotlin") fun node(): rust2.std.NonZeroU64
	@kotlin.jvm.JvmName("node") fun `node-java`(): rust2.std.NonZeroU64?
	@kotlin.jvm.Throws(ErrorException::class) fun exclude(prefix: rust2.std.Str): moq.OriginConsumer
	fun announced(): moq.AnnounceConsumer
	fun routes(): moq.OriginRoutes
	fun consume(): moq.OriginConsumer
	@kotlin.jvm.Throws(ErrorException::class) fun follow(path: rust2.std.Str, identity: moq.Identity?): moq.OriginFollowing
	@kotlin.jvm.Throws(ErrorException::class) fun scope(root: rust2.std.Str, prefixes: moq.PrefixesRef): moq.OriginConsumer
	@kotlin.jvm.Throws(ErrorException::class) suspend fun request(path: rust2.std.Str, identity: moq.Identity?): moq.BroadcastConsumer
	fun root(): moq.BorrowedPath
	fun allowed(): moq.Prefixes
	@kotlin.jvm.Throws(ErrorException::class) fun absolute(path: rust2.std.Str): moq.Path
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginConsumerRefMut : OriginConsumerRef {}
class BorrowedOriginConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedOriginConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class OriginConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OriginConsumerRefMut {
	override fun close()
	fun local(): moq.OriginConsumer
	fun withHidden(hidden: kotlin.Boolean): moq.OriginConsumer
	fun covering(): moq.OriginConsumer
	fun withStats(session: moq.StatsSession): moq.OriginConsumer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginDriverRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginDriverRefMut : OriginDriverRef {
	@kotlin.jvm.JvmName("poll-kotlin") @kotlin.jvm.Throws(ErrorException::class) fun poll(now: moq.ClockInstant, waiter: moq.WaiterRef): moq.ClockInstant?
	@kotlin.jvm.JvmName("poll") @kotlin.jvm.Throws(ErrorException::class) fun `poll-java`(_0: moq.ClockInstant?, _1: moq.WaiterRef): moq.ClockInstant?
}
class BorrowedOriginDriver internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedOriginDriverMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class OriginDriver internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OriginDriverRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginProducerRef {
	fun clone(): OriginProducer
	fun config(): moq.OriginConfig
	@kotlin.jvm.JvmName("node-kotlin") fun node(): rust2.std.NonZeroU64
	@kotlin.jvm.JvmName("node") fun `node-java`(): rust2.std.NonZeroU64?
	@kotlin.jvm.JvmName("isOwn-kotlin") fun isOwn(id: rust2.std.NonZeroU64): kotlin.Boolean
	@kotlin.jvm.JvmName("isOwn") fun `isOwn-java`(_0: rust2.std.NonZeroU64?): kotlin.Boolean
	@kotlin.jvm.Throws(ErrorException::class) fun route(path: rust2.std.Str, options: moq.OriginRouteOptions): moq.OriginRoute
	@kotlin.jvm.Throws(ErrorException::class) fun claim(prefix: rust2.std.Str, options: moq.OriginRouteOptions): moq.OriginClaim
	@kotlin.jvm.Throws(ErrorException::class) fun scope(root: rust2.std.Str, prefixes: moq.PrefixesRef): moq.OriginProducer
	@kotlin.jvm.Throws(ErrorException::class) fun exclude(prefix: rust2.std.Str): moq.OriginProducer
	@kotlin.jvm.Throws(ErrorException::class) fun mount(at: rust2.std.Str, target: rust2.std.Str): moq.OriginProducer
	fun consume(): moq.OriginConsumer
	fun root(): moq.BorrowedPath
	fun allowed(): moq.Prefixes
	@kotlin.jvm.Throws(ErrorException::class) fun absolute(path: rust2.std.Str): moq.Path
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginProducerRefMut : OriginProducerRef {}
class BorrowedOriginProducer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedOriginProducerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class OriginProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OriginProducerRefMut {
	override fun close()
	fun withStats(session: moq.StatsSession): moq.OriginProducer
	fun withLink(link: moq.OriginLink): moq.OriginProducer
	@kotlin.jvm.JvmName("withPriority-kotlin") fun withPriority(priority: moq.OriginPriority): moq.OriginProducer
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(config: moq.OriginConfig): kotlin.Pair<moq.OriginProducer, moq.OriginDriver>
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginRequestRef {
	fun path(): moq.BorrowedPath
	suspend fun unwanted()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginRequestRefMut : OriginRequestRef {}
class BorrowedOriginRequest internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedOriginRequestMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class OriginRequest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OriginRequestRefMut {
	override fun close()
	@kotlin.jvm.Throws(ErrorException::class) fun route(options: moq.OriginRouteOptions): moq.OriginRoute
	fun serveProducer(broadcast: moq.BroadcastProducerRef)
	fun serveConsumer(broadcast: moq.BroadcastConsumerRef)
	fun reject(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginRouteRef {
	fun clone(): OriginRoute
	fun broadcast(): moq.BorrowedBroadcastProducer
	fun identity(): moq.Identity
	@kotlin.jvm.Throws(ErrorException::class) fun announce()
	fun withdraw()
	fun isAnnounced(): kotlin.Boolean
	@kotlin.jvm.JvmName("setCost-kotlin") @kotlin.jvm.Throws(ErrorException::class) fun setCost(cost: moq.OriginCost)
	@kotlin.jvm.JvmName("setCost") @kotlin.jvm.Throws(ErrorException::class) fun `setCost-java`(_0: moq.OriginCost?)
	@kotlin.jvm.Throws(ErrorException::class) fun setAuth(auth: moq.AuthCredential?)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginRouteRefMut : OriginRouteRef {}
class BorrowedOriginRoute internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedOriginRouteMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class OriginRoute internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OriginRouteRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginRouteInfoRef {
	fun clone(): OriginRouteInfo
	fun identity(): moq.BorrowedIdentity
	@kotlin.jvm.JvmName("cost-kotlin") fun cost(): moq.OriginCost
	@kotlin.jvm.JvmName("cost") fun `cost-java`(): moq.OriginCost?
	fun available(): kotlin.Boolean
	fun draining(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginRouteInfoRefMut : OriginRouteInfoRef {}
class BorrowedOriginRouteInfo internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedOriginRouteInfoMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class OriginRouteInfo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OriginRouteInfoRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginRouteOptionsRef {
	fun clone(): OriginRouteOptions
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginRouteOptionsRefMut : OriginRouteOptionsRef {}
class BorrowedOriginRouteOptions internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedOriginRouteOptionsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class OriginRouteOptions internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OriginRouteOptionsRefMut {
	override fun close()
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("withCost-kotlin") fun withCost(cost: moq.OriginCost): moq.OriginRouteOptions
	fun withAuth(auth: moq.AuthCredential): moq.OriginRouteOptions
	@kotlin.jvm.JvmName("withIdentity") fun withIdentity(identity: moq.Identity, epoch: kotlin.ULong): moq.OriginRouteOptions
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.OriginRouteOptions
		@kotlin.jvm.JvmStatic fun hidden(): moq.OriginRouteOptions
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginRouteEventRef {
	fun clone(): OriginRouteEvent
	val kindGet: moq.OriginRouteKind
	val announceGet: moq.BorrowedAnnounceAnnounce
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginRouteEventRefMut : OriginRouteEventRef {
	fun kindSet(value: moq.OriginRouteKind)
	fun announceSet(value: moq.AnnounceAnnounce)
}
class BorrowedOriginRouteEvent internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedOriginRouteEventMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class OriginRouteEvent internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OriginRouteEventRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginRoutesRef {
	fun isClosed(): kotlin.Boolean
	suspend fun pollSynced()
	fun root(): moq.BorrowedPath
	@kotlin.jvm.Throws(ErrorException::class) fun absolute(prefix: rust2.std.Str): moq.Path
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface OriginRoutesRefMut : OriginRoutesRef {
	suspend fun next(): moq.OriginRouteEvent?
	fun tryNext(): moq.OriginRouteEvent?
}
class BorrowedOriginRoutes internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedOriginRoutesMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class OriginRoutes internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, OriginRoutesRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.OriginRouteEvent>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AnnounceConsumerRef {
	fun isClosed(): kotlin.Boolean
	suspend fun pollSynced()
	fun root(): moq.BorrowedPath
	@kotlin.jvm.Throws(ErrorException::class) fun absolute(prefix: rust2.std.Str): moq.Path
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AnnounceConsumerRefMut : AnnounceConsumerRef {
	suspend fun next(): moq.AnnounceEvent?
	fun tryNext(): moq.AnnounceEvent?
}
class BorrowedAnnounceConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedAnnounceConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class AnnounceConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AnnounceConsumerRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.AnnounceEvent>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AnnounceEventRef {
	fun clone(): AnnounceEvent
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AnnounceEventRefMut : AnnounceEventRef {}
class BorrowedAnnounceEvent internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedAnnounceEventMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class AnnounceEvent internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AnnounceEventRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AnnounceAnnounceRef {
	fun clone(): AnnounceAnnounce
	val prefixGet: moq.BorrowedPath
	val routeGet: moq.BorrowedOriginRouteInfo
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface AnnounceAnnounceRefMut : AnnounceAnnounceRef {
	fun prefixSet(value: moq.Path)
	fun routeSet(value: moq.OriginRouteInfo)
}
class BorrowedAnnounceAnnounce internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedAnnounceAnnounceMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class AnnounceAnnounce internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, AnnounceAnnounceRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangStatsSnapshotRef {
	fun clone(): HangStatsSnapshot
	val transportGet: moq.BorrowedHangStatsTransport
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangStatsSnapshotRefMut : HangStatsSnapshotRef {
	fun transportSet(value: moq.HangStatsTransport)
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>)
}
class BorrowedHangStatsSnapshot internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangStatsSnapshotMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangStatsSnapshot internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangStatsSnapshotRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangStatsSnapshot
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangStatsSnapshotStringRef {
	fun clone(): HangStatsSnapshotString
	val transportGet: moq.BorrowedHangStatsTransport
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangStatsSnapshotStringRefMut : HangStatsSnapshotStringRef {
	fun transportSet(value: moq.HangStatsTransport)
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>)
	fun extSet(value: rust2.std.Str)
}
class BorrowedHangStatsSnapshotString internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangStatsSnapshotStringMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangStatsSnapshotString internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangStatsSnapshotStringRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>
	val extGet: rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangStatsSnapshotString
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangStatsRenditionRef {
	fun clone(): HangStatsRendition
	@get:kotlin.jvm.JvmName("getFramesGet") val framesGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getBytesGet") val bytesGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getKeyframesGet") val keyframesGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getSkippedGet") val skippedGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangStatsRenditionRefMut : HangStatsRenditionRef {
	@kotlin.jvm.JvmName("framesSet") fun framesSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("bytesSet") fun bytesSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("keyframesSet") fun keyframesSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("skippedSet") fun skippedSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
}
class BorrowedHangStatsRendition internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangStatsRenditionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangStatsRendition internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangStatsRenditionRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangStatsRendition
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangStatsTransportRef {
	fun clone(): HangStatsTransport
	val rttGet: rust2.std.Duration?
	@get:kotlin.jvm.JvmName("getRateGet") val rateGet: kotlin.ULong?
	@get:kotlin.jvm.JvmName("getLostBytesGet") val lostBytesGet: kotlin.ULong?
	@get:kotlin.jvm.JvmName("getLostPacketsGet") val lostPacketsGet: kotlin.ULong?
	@get:kotlin.jvm.JvmName("getSentBytesGet") val sentBytesGet: kotlin.ULong?
	val uptimeGet: rust2.std.Duration?
	val ageGet: rust2.std.Duration?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangStatsTransportRefMut : HangStatsTransportRef {
	fun rttSet(value: rust2.std.Duration?)
	@kotlin.jvm.JvmName("rateSet") fun rateSet(value: kotlin.ULong?)
	@kotlin.jvm.JvmName("lostBytesSet") fun lostBytesSet(value: kotlin.ULong?)
	@kotlin.jvm.JvmName("lostPacketsSet") fun lostPacketsSet(value: kotlin.ULong?)
	@kotlin.jvm.JvmName("sentBytesSet") fun sentBytesSet(value: kotlin.ULong?)
	fun uptimeSet(value: rust2.std.Duration?)
	fun ageSet(value: rust2.std.Duration?)
}
class BorrowedHangStatsTransport internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangStatsTransportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangStatsTransport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangStatsTransportRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangStatsTransport
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangEchoSnapshotRef {
	fun clone(): HangEchoSnapshot
	val transportGet: moq.BorrowedHangStatsTransport
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangEchoSnapshotRefMut : HangEchoSnapshotRef {
	fun transportSet(value: moq.HangStatsTransport)
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangEchoRendition>>)
}
class BorrowedHangEchoSnapshot internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangEchoSnapshotMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangEchoSnapshot internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangEchoSnapshotRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangEchoRendition>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangEchoSnapshot
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangEchoSnapshotStringRef {
	fun clone(): HangEchoSnapshotString
	val transportGet: moq.BorrowedHangStatsTransport
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangEchoSnapshotStringRefMut : HangEchoSnapshotStringRef {
	fun transportSet(value: moq.HangStatsTransport)
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangEchoRendition>>)
	fun extSet(value: rust2.std.Str)
}
class BorrowedHangEchoSnapshotString internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangEchoSnapshotStringMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangEchoSnapshotString internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangEchoSnapshotStringRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangEchoRendition>>
	val extGet: rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangEchoSnapshotString
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangEchoRenditionRef {
	fun clone(): HangEchoRendition
	@get:kotlin.jvm.JvmName("getFramesGet") val framesGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getBytesGet") val bytesGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getDecodedGet") val decodedGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getLateGet") val lateGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getErrorsGet") val errorsGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getStallsGet") val stallsGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getUnderrunsGet") val underrunsGet: kotlin.ULong
	val stalledGet: rust2.std.Duration
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangEchoRenditionRefMut : HangEchoRenditionRef {
	@kotlin.jvm.JvmName("framesSet") fun framesSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("bytesSet") fun bytesSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("decodedSet") fun decodedSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("lateSet") fun lateSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("errorsSet") fun errorsSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("stallsSet") fun stallsSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("underrunsSet") fun underrunsSet(value: kotlin.ULong)
	fun stalledSet(value: rust2.std.Duration)
	fun arrivalSet(value: moq.HangEchoArrival?)
}
class BorrowedHangEchoRendition internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangEchoRenditionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangEchoRendition internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangEchoRenditionRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val arrivalGet: moq.HangEchoArrival?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangEchoRendition
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangEchoArrivalRef {
	fun clone(): HangEchoArrival
	val timestampGet: moq.Timestamp
	@get:kotlin.jvm.JvmName("getWallGet-kotlin") val wallGet: moq.ClockWall
	@kotlin.jvm.JvmName("getWallGet") fun `getWallGet-java`(): moq.ClockWall?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangEchoArrivalRefMut : HangEchoArrivalRef {
	fun timestampSet(value: moq.Timestamp)
	@kotlin.jvm.JvmName("wallSet-kotlin") fun wallSet(value: moq.ClockWall)
	@kotlin.jvm.JvmName("wallSet") fun `wallSet-java`(_0: moq.ClockWall?)
}
class BorrowedHangEchoArrival internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangEchoArrivalMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangEchoArrival internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangEchoArrivalRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") fun new(timestamp: moq.Timestamp, wall: moq.ClockWall): moq.HangEchoArrival
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthObserverRef {
	fun clone(): HangHealthObserver
	val pathGet: moq.BorrowedPath
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthObserverRefMut : HangHealthObserverRef {
	fun pathSet(value: moq.Path)
	fun identitySet(value: moq.Identity?)
}
class BorrowedHangHealthObserver internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangHealthObserverMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangHealthObserver internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangHealthObserverRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val identityGet: moq.Identity?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(path: moq.Path, identity: moq.Identity?): moq.HangHealthObserver
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthReportEchoSnapshotStringRef {
	fun clone(): HangHealthReportEchoSnapshotString
	val observerGet: moq.BorrowedHangHealthObserver
	val snapshotGet: moq.BorrowedHangEchoSnapshotString
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthReportEchoSnapshotStringRefMut : HangHealthReportEchoSnapshotStringRef {
	fun observerSet(value: moq.HangHealthObserver)
	fun snapshotSet(value: moq.HangEchoSnapshotString)
}
class BorrowedHangHealthReportEchoSnapshotString internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangHealthReportEchoSnapshotStringMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangHealthReportEchoSnapshotString internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangHealthReportEchoSnapshotStringRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(observer: moq.HangHealthObserver, snapshot: moq.HangEchoSnapshotString): moq.HangHealthReportEchoSnapshotString
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthReportStatsSnapshotStringRef {
	fun clone(): HangHealthReportStatsSnapshotString
	val observerGet: moq.BorrowedHangHealthObserver
	val snapshotGet: moq.BorrowedHangStatsSnapshotString
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthReportStatsSnapshotStringRefMut : HangHealthReportStatsSnapshotStringRef {
	fun observerSet(value: moq.HangHealthObserver)
	fun snapshotSet(value: moq.HangStatsSnapshotString)
}
class BorrowedHangHealthReportStatsSnapshotString internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangHealthReportStatsSnapshotStringMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangHealthReportStatsSnapshotString internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangHealthReportStatsSnapshotStringRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(observer: moq.HangHealthObserver, snapshot: moq.HangStatsSnapshotString): moq.HangHealthReportStatsSnapshotString
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthThresholdsRef {
	fun clone(): HangHealthThresholds
	val staleGet: rust2.std.Duration
	val transportGet: moq.BorrowedHangHealthTransportThresholds
	val publisherGet: moq.BorrowedHangHealthPublisherThresholds
	val viewerGet: moq.BorrowedHangHealthViewerThresholds
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthThresholdsRefMut : HangHealthThresholdsRef {
	fun staleSet(value: rust2.std.Duration)
	fun transportSet(value: moq.HangHealthTransportThresholds)
	fun publisherSet(value: moq.HangHealthPublisherThresholds)
	fun viewerSet(value: moq.HangHealthViewerThresholds)
}
class BorrowedHangHealthThresholds internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangHealthThresholdsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangHealthThresholds internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangHealthThresholdsRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangHealthThresholds
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthTransportThresholdsRef {
	fun clone(): HangHealthTransportThresholds
	val rttGet: moq.HangHealthLimitsDuration
	val lossGet: moq.HangHealthLimitsF64
	val headroomGet: moq.HangHealthLimitsF64
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthTransportThresholdsRefMut : HangHealthTransportThresholdsRef {
	fun rttSet(value: moq.HangHealthLimitsDuration)
	fun lossSet(value: moq.HangHealthLimitsF64)
	fun headroomSet(value: moq.HangHealthLimitsF64)
}
class BorrowedHangHealthTransportThresholds internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangHealthTransportThresholdsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangHealthTransportThresholds internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangHealthTransportThresholdsRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthPublisherThresholdsRef {
	fun clone(): HangHealthPublisherThresholds
	val skippedGet: moq.HangHealthLimitsF64
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthPublisherThresholdsRefMut : HangHealthPublisherThresholdsRef {
	fun skippedSet(value: moq.HangHealthLimitsF64)
}
class BorrowedHangHealthPublisherThresholds internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangHealthPublisherThresholdsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangHealthPublisherThresholds internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangHealthPublisherThresholdsRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthViewerThresholdsRef {
	fun clone(): HangHealthViewerThresholds
	val lateGet: moq.HangHealthLimitsF64
	val errorsGet: moq.HangHealthLimitsF64
	val stalledGet: moq.HangHealthLimitsF64
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthViewerThresholdsRefMut : HangHealthViewerThresholdsRef {
	fun lateSet(value: moq.HangHealthLimitsF64)
	fun errorsSet(value: moq.HangHealthLimitsF64)
	fun stalledSet(value: moq.HangHealthLimitsF64)
}
class BorrowedHangHealthViewerThresholds internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangHealthViewerThresholdsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangHealthViewerThresholds internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangHealthViewerThresholdsRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthEvidenceRef {
	fun clone(): HangHealthEvidence
	val inputGet: moq.HangHealthInput
	val valueGet: kotlin.Double?
	val verdictGet: moq.HangHealthVerdict
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthEvidenceRefMut : HangHealthEvidenceRef {
	fun inputSet(value: moq.HangHealthInput)
	fun valueSet(value: kotlin.Double?)
	fun verdictSet(value: moq.HangHealthVerdict)
}
class BorrowedHangHealthEvidence internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangHealthEvidenceMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangHealthEvidence internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangHealthEvidenceRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthConnectionRef {
	fun clone(): HangHealthConnection
	val verdictGet: moq.HangHealthVerdict
	val staleGet: kotlin.Boolean
	@get:kotlin.jvm.JvmName("getLostBytesGet") val lostBytesGet: kotlin.ULong?
	@get:kotlin.jvm.JvmName("getLostPacketsGet") val lostPacketsGet: kotlin.ULong?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthConnectionRefMut : HangHealthConnectionRef {
	fun verdictSet(value: moq.HangHealthVerdict)
	fun evidenceSet(value: kotlin.collections.List<moq.HangHealthEvidence>)
	fun staleSet(value: kotlin.Boolean)
	@kotlin.jvm.JvmName("lostBytesSet") fun lostBytesSet(value: kotlin.ULong?)
	@kotlin.jvm.JvmName("lostPacketsSet") fun lostPacketsSet(value: kotlin.ULong?)
}
class BorrowedHangHealthConnection internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangHealthConnectionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangHealthConnection internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangHealthConnectionRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val evidenceGet: kotlin.collections.List<moq.HangHealthEvidence>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangHealthConnection
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthRenditionRef {
	fun clone(): HangHealthRendition
	val verdictGet: moq.HangHealthVerdict
	@get:kotlin.jvm.JvmName("getFramesGet") val framesGet: kotlin.ULong?
	@get:kotlin.jvm.JvmName("getBytesGet") val bytesGet: kotlin.ULong?
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangHealthRenditionRefMut : HangHealthRenditionRef {
	fun verdictSet(value: moq.HangHealthVerdict)
	fun evidenceSet(value: kotlin.collections.List<moq.HangHealthEvidence>)
	@kotlin.jvm.JvmName("framesSet") fun framesSet(value: kotlin.ULong?)
	@kotlin.jvm.JvmName("bytesSet") fun bytesSet(value: kotlin.ULong?)
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
}
class BorrowedHangHealthRendition internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangHealthRenditionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangHealthRendition internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangHealthRenditionRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val evidenceGet: kotlin.collections.List<moq.HangHealthEvidence>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangHealthRendition
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalog_Extra_Ref {
	fun clone(): HangCatalog_Extra_
	fun iter(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.Json>>
	@kotlin.jvm.JvmName("len-kotlin") fun len(): rust2.std.USize
	@kotlin.jvm.JvmName("len") fun `len-java`(): rust2.std.USize?
	fun isEmpty(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalog_Extra_RefMut : HangCatalog_Extra_Ref {
	@kotlin.jvm.Throws(HangErrorException::class) fun set(name: rust2.std.Str, value: moq.Json)
}
class BorrowedHangCatalog_Extra_ internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalog_Extra_Mut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalog_Extra_ internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalog_Extra_RefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun get(name: rust2.std.Str): moq.Json?
	fun remove(name: rust2.std.Str): moq.Json?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalog_Extra_
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogSkippedRef {
	fun clone(): HangCatalogSkipped
	fun isEmpty(): kotlin.Boolean
	@kotlin.jvm.JvmName("version") fun version(): kotlin.ULong?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogSkippedRefMut : HangCatalogSkippedRef {
	fun videoSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>)
	fun audioSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>)
	fun textSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>)
	fun jsonSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>)
	fun binarySet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>)
	fun includeSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>)
}
class BorrowedHangCatalogSkipped internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogSkippedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogSkipped internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogSkippedRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val videoGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>
	val audioGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>
	val textGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>
	val jsonGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>
	val binaryGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>
	val includeGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogSkipped
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogConsumerRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogConsumerRefMut : HangCatalogConsumerRef {
	@kotlin.jvm.Throws(HangErrorException::class) suspend fun pollInfo(): moq.TrackInfo
	@kotlin.jvm.Throws(HangErrorException::class) suspend fun pollNext(): moq.MoqJsonTimedCatalog?
}
class BorrowedHangCatalogConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogConsumerRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackConsumer, delay: rust2.std.Duration): moq.HangCatalogConsumer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogAudioRef {
	fun clone(): HangCatalogAudio
	fun isEmpty(): kotlin.Boolean
	fun enabled(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogAudioConfig>>
	fun ranked(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogAudioConfig>>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogAudioRefMut : HangCatalogAudioRef {
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogAudioConfig>>)
}
class BorrowedHangCatalogAudio internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogAudioMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogAudio internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogAudioRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogAudioConfig>>
	@kotlin.jvm.Throws(HangErrorException::class) fun insert(name: rust2.std.Str, config: moq.HangCatalogAudioConfig)
	fun remove(name: rust2.std.Str): moq.HangCatalogAudioConfig?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogAudio
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogAudioConfigRef {
	fun clone(): HangCatalogAudioConfig
	@get:kotlin.jvm.JvmName("getSampleRateGet") val sampleRateGet: kotlin.UInt
	@get:kotlin.jvm.JvmName("getChannelCountGet") val channelCountGet: kotlin.UInt
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	val enabledGet: kotlin.Boolean
	val containerGet: moq.BorrowedHangCatalogContainer
	val jitterGet: rust2.std.Duration?
	val warmupGet: rust2.std.Duration?
	val delayGet: rust2.std.Duration?
	fun sameIdentity(other: moq.HangCatalogAudioConfigRef): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogAudioConfigRefMut : HangCatalogAudioConfigRef {
	fun broadcastSet(value: moq.PathRelative?)
	fun trackSet(value: rust2.std.Str?)
	fun labelSet(value: rust2.std.Str?)
	fun codecSet(value: moq.HangCatalogAudioCodec)
	@kotlin.jvm.JvmName("sampleRateSet") fun sampleRateSet(value: kotlin.UInt)
	@kotlin.jvm.JvmName("channelCountSet") fun channelCountSet(value: kotlin.UInt)
	fun layoutSet(value: moq.HangCatalogAudioLayout?)
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	fun enabledSet(value: kotlin.Boolean)
	fun descriptionSet(value: rust2.std.Bytes?)
	fun containerSet(value: moq.HangCatalogContainer)
	fun jitterSet(value: rust2.std.Duration?)
	fun warmupSet(value: rust2.std.Duration?)
	fun delaySet(value: rust2.std.Duration?)
}
class BorrowedHangCatalogAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogAudioConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val broadcastGet: moq.PathRelative?
	val trackGet: rust2.std.Str?
	val labelGet: rust2.std.Str?
	val codecGet: moq.HangCatalogAudioCodec
	val layoutGet: moq.HangCatalogAudioLayout?
	val descriptionGet: rust2.std.Bytes?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(codec: moq.HangCatalogAudioCodec, sampleRate: kotlin.UInt, channelCount: kotlin.UInt): moq.HangCatalogAudioConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogBinaryRef {
	fun clone(): HangCatalogBinary
	fun isEmpty(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogBinaryRefMut : HangCatalogBinaryRef {
	fun tracksSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogBinaryConfig>>)
}
class BorrowedHangCatalogBinary internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogBinaryMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogBinary internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogBinaryRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val tracksGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogBinaryConfig>>
	@kotlin.jvm.Throws(HangErrorException::class) fun insert(name: rust2.std.Str, config: moq.HangCatalogBinaryConfig)
	fun remove(name: rust2.std.Str): moq.HangCatalogBinaryConfig?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogBinary
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogBinaryConfigRef {
	fun clone(): HangCatalogBinaryConfig
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	val jitterGet: rust2.std.Duration?
	val delayGet: rust2.std.Duration?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogBinaryConfigRefMut : HangCatalogBinaryConfigRef {
	fun broadcastSet(value: moq.PathRelative?)
	fun trackSet(value: rust2.std.Str?)
	fun modeSet(value: moq.HangCatalogMode)
	fun mimeSet(value: rust2.std.Str?)
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	fun jitterSet(value: rust2.std.Duration?)
	fun delaySet(value: rust2.std.Duration?)
	fun extraSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.Json>>)
}
class BorrowedHangCatalogBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogBinaryConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val broadcastGet: moq.PathRelative?
	val trackGet: rust2.std.Str?
	val modeGet: moq.HangCatalogMode
	val mimeGet: rust2.std.Str?
	val extraGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.Json>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(mode: moq.HangCatalogMode): moq.HangCatalogBinaryConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogContainerRef {
	fun clone(): HangCatalogContainer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogContainerRefMut : HangCatalogContainerRef {}
class BorrowedHangCatalogContainer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogContainerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogContainer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogContainerRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogContainer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogEchoRef {
	fun clone(): HangCatalogEcho
	val pathGet: moq.BorrowedPathRelative
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogEchoRefMut : HangCatalogEchoRef {
	fun pathSet(value: moq.PathRelative)
}
class BorrowedHangCatalogEcho internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogEchoMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogEcho internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogEchoRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(path: moq.PathRelative): moq.HangCatalogEcho
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogIncludeRef {
	fun clone(): HangCatalogInclude
	val broadcastGet: moq.BorrowedPathRelative
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogIncludeRefMut : HangCatalogIncludeRef {
	fun broadcastSet(value: moq.PathRelative)
}
class BorrowedHangCatalogInclude internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogIncludeMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogInclude internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogIncludeRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.PathRelative): moq.HangCatalogInclude
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogJsonRef {
	fun clone(): HangCatalogJson
	fun isEmpty(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogJsonRefMut : HangCatalogJsonRef {
	fun tracksSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogJsonConfig>>)
}
class BorrowedHangCatalogJson internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogJsonMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogJson internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogJsonRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val tracksGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogJsonConfig>>
	@kotlin.jvm.Throws(HangErrorException::class) fun insert(name: rust2.std.Str, config: moq.HangCatalogJsonConfig)
	fun remove(name: rust2.std.Str): moq.HangCatalogJsonConfig?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogJson
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogJsonConfigRef {
	fun clone(): HangCatalogJsonConfig
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	val jitterGet: rust2.std.Duration?
	val delayGet: rust2.std.Duration?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogJsonConfigRefMut : HangCatalogJsonConfigRef {
	fun broadcastSet(value: moq.PathRelative?)
	fun trackSet(value: rust2.std.Str?)
	fun modeSet(value: moq.HangCatalogMode)
	fun schemaSet(value: rust2.std.Str?)
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	fun jitterSet(value: rust2.std.Duration?)
	fun delaySet(value: rust2.std.Duration?)
	fun extraSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.Json>>)
}
class BorrowedHangCatalogJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogJsonConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val broadcastGet: moq.PathRelative?
	val trackGet: rust2.std.Str?
	val modeGet: moq.HangCatalogMode
	val schemaGet: rust2.std.Str?
	val extraGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.Json>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(mode: moq.HangCatalogMode): moq.HangCatalogJsonConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogStatsRef {
	fun clone(): HangCatalogStats
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogStatsRefMut : HangCatalogStatsRef {
	fun trackSet(value: rust2.std.Str)
}
class BorrowedHangCatalogStats internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogStatsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogStats internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogStatsRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val trackGet: rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: rust2.std.Str): moq.HangCatalogStats
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogTextRef {
	fun clone(): HangCatalogText
	fun isEmpty(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogTextRefMut : HangCatalogTextRef {
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogTextConfig>>)
}
class BorrowedHangCatalogText internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogTextMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogText internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogTextRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogTextConfig>>
	@kotlin.jvm.Throws(HangErrorException::class) fun insert(name: rust2.std.Str, config: moq.HangCatalogTextConfig)
	fun remove(name: rust2.std.Str): moq.HangCatalogTextConfig?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogText
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogTextConfigRef {
	fun clone(): HangCatalogTextConfig
	val containerGet: moq.BorrowedHangCatalogContainer
	val jitterGet: rust2.std.Duration?
	val delayGet: rust2.std.Duration?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogTextConfigRefMut : HangCatalogTextConfigRef {
	fun broadcastSet(value: moq.PathRelative?)
	fun trackSet(value: rust2.std.Str?)
	fun formatSet(value: moq.HangCatalogTextFormat)
	fun roleSet(value: moq.HangCatalogTextRole)
	fun langSet(value: rust2.std.Str?)
	fun labelSet(value: rust2.std.Str?)
	fun containerSet(value: moq.HangCatalogContainer)
	fun jitterSet(value: rust2.std.Duration?)
	fun delaySet(value: rust2.std.Duration?)
}
class BorrowedHangCatalogTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogTextConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val broadcastGet: moq.PathRelative?
	val trackGet: rust2.std.Str?
	val formatGet: moq.HangCatalogTextFormat
	val roleGet: moq.HangCatalogTextRole
	val langGet: rust2.std.Str?
	val labelGet: rust2.std.Str?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(format: moq.HangCatalogTextFormat): moq.HangCatalogTextConfig
	}
}
class HangCatalogTimeline internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogTimeline
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val clockGet: moq.HangCatalogClock?
	fun clockSet(value: moq.HangCatalogClock?)
	val intervalGet: rust2.std.Duration?
	fun intervalSet(value: rust2.std.Duration?)
	fun isEmpty(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogTimeline
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogColorRef {
	fun clone(): HangCatalogColor
	@get:kotlin.jvm.JvmName("getPrimariesGet") val primariesGet: kotlin.UByte?
	@get:kotlin.jvm.JvmName("getTransferGet") val transferGet: kotlin.UByte?
	@get:kotlin.jvm.JvmName("getMatrixGet") val matrixGet: kotlin.UByte?
	val rangeGet: moq.HangCatalogColorRange?
	val masteringGet: moq.HangCatalogMastering?
	val contentLightGet: moq.HangCatalogContentLight?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogColorRefMut : HangCatalogColorRef {
	@kotlin.jvm.JvmName("primariesSet") fun primariesSet(value: kotlin.UByte?)
	@kotlin.jvm.JvmName("transferSet") fun transferSet(value: kotlin.UByte?)
	@kotlin.jvm.JvmName("matrixSet") fun matrixSet(value: kotlin.UByte?)
	fun rangeSet(value: moq.HangCatalogColorRange?)
	fun masteringSet(value: moq.HangCatalogMastering?)
	fun contentLightSet(value: moq.HangCatalogContentLight?)
}
class BorrowedHangCatalogColor internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogColorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogColor internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogColorRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogColor
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogProjectionRef {
	fun clone(): HangCatalogProjection
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogProjectionRefMut : HangCatalogProjectionRef {}
class BorrowedHangCatalogProjection internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogProjectionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogProjection internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogProjectionRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogProjection
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogVideoRef {
	fun clone(): HangCatalogVideo
	val rotationGet: kotlin.Double?
	val flipGet: kotlin.Boolean?
	fun isEmpty(): kotlin.Boolean
	fun enabled(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogVideoConfig>>
	fun ranked(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogVideoConfig>>
	fun orientation(config: moq.HangCatalogVideoConfigRef): moq.HangCatalogOrientation?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogVideoRefMut : HangCatalogVideoRef {
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogVideoConfig>>)
	fun displaySet(value: moq.HangCatalogDisplay?)
	fun rotationSet(value: kotlin.Double?)
	fun flipSet(value: kotlin.Boolean?)
	@kotlin.jvm.Throws(HangErrorException::class) fun setProperties(properties: moq.HangCatalogVideoProperties)
}
class BorrowedHangCatalogVideo internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogVideoMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogVideo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogVideoRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogVideoConfig>>
	val displayGet: moq.HangCatalogDisplay?
	@kotlin.jvm.Throws(HangErrorException::class) fun insert(name: rust2.std.Str, config: moq.HangCatalogVideoConfig)
	fun remove(name: rust2.std.Str): moq.HangCatalogVideoConfig?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogVideo
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogVideoPropertiesRef {
	fun clone(): HangCatalogVideoProperties
	val rotationGet: kotlin.Double?
	val flipGet: kotlin.Boolean?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogVideoPropertiesRefMut : HangCatalogVideoPropertiesRef {
	fun displaySet(value: moq.HangCatalogDisplay?)
	fun rotationSet(value: kotlin.Double?)
	fun flipSet(value: kotlin.Boolean?)
}
class BorrowedHangCatalogVideoProperties internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogVideoPropertiesMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogVideoProperties internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogVideoPropertiesRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val displayGet: moq.HangCatalogDisplay?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogVideoProperties
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogVideoConfigRef {
	fun clone(): HangCatalogVideoConfig
	@get:kotlin.jvm.JvmName("getCodedWidthGet") val codedWidthGet: kotlin.UInt?
	@get:kotlin.jvm.JvmName("getCodedHeightGet") val codedHeightGet: kotlin.UInt?
	@get:kotlin.jvm.JvmName("getDisplayAspectWidthGet") val displayAspectWidthGet: kotlin.UInt?
	@get:kotlin.jvm.JvmName("getDisplayAspectHeightGet") val displayAspectHeightGet: kotlin.UInt?
	val interlacedGet: kotlin.Boolean
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	val enabledGet: kotlin.Boolean
	val preferenceGet: kotlin.Int
	val framerateGet: kotlin.Double?
	@get:kotlin.jvm.JvmName("getReorderGet") val reorderGet: kotlin.UByte?
	val optimizeForLatencyGet: kotlin.Boolean?
	val containerGet: moq.BorrowedHangCatalogContainer
	val jitterGet: rust2.std.Duration?
	val delayGet: rust2.std.Duration?
	fun sameIdentity(other: moq.HangCatalogVideoConfigRef): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface HangCatalogVideoConfigRefMut : HangCatalogVideoConfigRef {
	fun broadcastSet(value: moq.PathRelative?)
	fun trackSet(value: rust2.std.Str?)
	fun labelSet(value: rust2.std.Str?)
	fun codecSet(value: moq.HangCatalogVideoCodec)
	fun descriptionSet(value: rust2.std.Bytes?)
	@kotlin.jvm.JvmName("codedWidthSet") fun codedWidthSet(value: kotlin.UInt?)
	@kotlin.jvm.JvmName("codedHeightSet") fun codedHeightSet(value: kotlin.UInt?)
	@kotlin.jvm.JvmName("displayAspectWidthSet") fun displayAspectWidthSet(value: kotlin.UInt?)
	@kotlin.jvm.JvmName("displayAspectHeightSet") fun displayAspectHeightSet(value: kotlin.UInt?)
	fun colorSet(value: moq.HangCatalogColor?)
	fun projectionSet(value: moq.HangCatalogProjection?)
	fun stereoSet(value: moq.HangCatalogStereo?)
	fun interlacedSet(value: kotlin.Boolean)
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	fun enabledSet(value: kotlin.Boolean)
	fun preferenceSet(value: kotlin.Int)
	fun framerateSet(value: kotlin.Double?)
	@kotlin.jvm.JvmName("reorderSet") fun reorderSet(value: kotlin.UByte?)
	fun optimizeForLatencySet(value: kotlin.Boolean?)
	fun containerSet(value: moq.HangCatalogContainer)
	fun jitterSet(value: rust2.std.Duration?)
	fun delaySet(value: rust2.std.Duration?)
}
class BorrowedHangCatalogVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedHangCatalogVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class HangCatalogVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, HangCatalogVideoConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val broadcastGet: moq.PathRelative?
	val trackGet: rust2.std.Str?
	val labelGet: rust2.std.Str?
	val codecGet: moq.HangCatalogVideoCodec
	val descriptionGet: rust2.std.Bytes?
	val colorGet: moq.HangCatalogColor?
	val projectionGet: moq.HangCatalogProjection?
	val stereoGet: moq.HangCatalogStereo?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(codec: moq.HangCatalogVideoCodec): moq.HangCatalogVideoConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogConsumerRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogConsumerRefMut : MuxCatalogConsumerRef {}
class BorrowedMuxCatalogConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogConsumerRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) suspend fun new(broadcast: moq.BroadcastConsumerRef, format: moq.MuxCatalogCatalogFormat): moq.MuxCatalogConsumer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogConsumerExtraRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogConsumerExtraRefMut : MuxCatalogConsumerExtraRef {}
class BorrowedMuxCatalogConsumerExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogConsumerExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogConsumerExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogConsumerExtraRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) suspend fun new(broadcast: moq.BroadcastConsumerRef, format: moq.MuxCatalogCatalogFormat): moq.MuxCatalogConsumerExtra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogConsumerExtRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogConsumerExtRefMut : MuxCatalogConsumerExtRef {}
class BorrowedMuxCatalogConsumerExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogConsumerExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogConsumerExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogConsumerExtRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) suspend fun new(broadcast: moq.BroadcastConsumerRef, format: moq.MuxCatalogCatalogFormat): moq.MuxCatalogConsumerExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogEstimateRef {
	fun clone(): MuxCatalogEstimate
	val jitterGet: rust2.std.Duration?
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	val delayGet: rust2.std.Duration?
	val framerateGet: kotlin.Double?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogEstimateRefMut : MuxCatalogEstimateRef {
	fun jitterSet(value: rust2.std.Duration?)
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	fun delaySet(value: rust2.std.Duration?)
	fun framerateSet(value: kotlin.Double?)
}
class BorrowedMuxCatalogEstimate internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogEstimateMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogEstimate internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogEstimateRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun withJitter(jitter: rust2.std.Duration?): moq.MuxCatalogEstimate
	@kotlin.jvm.JvmName("withBitrate") fun withBitrate(bitrate: kotlin.ULong?): moq.MuxCatalogEstimate
	fun withDelay(delay: rust2.std.Duration?): moq.MuxCatalogEstimate
	fun withFramerate(framerate: kotlin.Double?): moq.MuxCatalogEstimate
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCatalogEstimate
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogConfigRef {
	fun clone(): MuxCatalogConfig
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogConfigRefMut : MuxCatalogConfigRef {}
class BorrowedMuxCatalogConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogConfigRefMut {
	override fun close()
	fun withCatalogExtra(catalog: moq.HangCatalog_Extra): moq.MuxCatalogConfigExtra
	fun withCatalogExt(catalog: moq.HangCatalogExt): moq.MuxCatalogConfigExt
	fun withCatalogUnit(catalog: moq.HangCatalog): moq.MuxCatalogConfig
	fun withClock(clock: moq.MuxClock): moq.MuxCatalogConfig
	fun withMaxAge(maxAge: rust2.std.Duration?): moq.MuxCatalogConfig
	fun withBandwidth(bandwidth: moq.BandwidthAllocator): moq.MuxCatalogConfig
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCatalogConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogConfigExtraRef {
	fun clone(): MuxCatalogConfigExtra
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogConfigExtraRefMut : MuxCatalogConfigExtraRef {}
class BorrowedMuxCatalogConfigExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogConfigExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogConfigExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogConfigExtraRefMut {
	override fun close()
	fun withCatalogExtra(catalog: moq.HangCatalog_Extra): moq.MuxCatalogConfigExtra
	fun withCatalogExt(catalog: moq.HangCatalogExt): moq.MuxCatalogConfigExt
	fun withCatalogUnit(catalog: moq.HangCatalog): moq.MuxCatalogConfig
	fun withClock(clock: moq.MuxClock): moq.MuxCatalogConfigExtra
	fun withMaxAge(maxAge: rust2.std.Duration?): moq.MuxCatalogConfigExtra
	fun withBandwidth(bandwidth: moq.BandwidthAllocator): moq.MuxCatalogConfigExtra
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogConfigExtRef {
	fun clone(): MuxCatalogConfigExt
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogConfigExtRefMut : MuxCatalogConfigExtRef {}
class BorrowedMuxCatalogConfigExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogConfigExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogConfigExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogConfigExtRefMut {
	override fun close()
	fun withCatalogExtra(catalog: moq.HangCatalog_Extra): moq.MuxCatalogConfigExtra
	fun withCatalogExt(catalog: moq.HangCatalogExt): moq.MuxCatalogConfigExt
	fun withCatalogUnit(catalog: moq.HangCatalog): moq.MuxCatalogConfig
	fun withClock(clock: moq.MuxClock): moq.MuxCatalogConfigExt
	fun withMaxAge(maxAge: rust2.std.Duration?): moq.MuxCatalogConfigExt
	fun withBandwidth(bandwidth: moq.BandwidthAllocator): moq.MuxCatalogConfigExt
}
class MuxCatalogGuard internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun commit()
	val videoGet: moq.HangCatalogVideo
	fun videoSet(value: moq.HangCatalogVideo)
	val audioGet: moq.HangCatalogAudio
	fun audioSet(value: moq.HangCatalogAudio)
	val syncGet: moq.HangCatalogTimeline
	fun syncSet(value: moq.HangCatalogTimeline)
	val textGet: moq.HangCatalogText
	fun textSet(value: moq.HangCatalogText)
	val jsonGet: moq.HangCatalogJson
	fun jsonSet(value: moq.HangCatalogJson)
	val binaryGet: moq.HangCatalogBinary
	fun binarySet(value: moq.HangCatalogBinary)
	val statsGet: moq.HangCatalogStats?
	fun statsSet(value: moq.HangCatalogStats?)
	val echoGet: moq.HangCatalogEcho?
	fun echoSet(value: moq.HangCatalogEcho?)
	val includeGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogInclude>>
	fun includeSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogInclude>>)
	val skippedGet: moq.HangCatalogSkipped
	fun skippedSet(value: moq.HangCatalogSkipped)
	@kotlin.jvm.Throws(HangErrorException::class) fun checkRenditions()
	fun withoutExt(): moq.HangCatalog
	@kotlin.jvm.Throws(HangErrorException::class) fun toJson(): rust2.std.Str
	@kotlin.jvm.Throws(HangErrorException::class) fun toVec(): rust2.std.Bytes
	@kotlin.jvm.Throws(HangErrorException::class) fun toWriter(writer: rust2.std.Bytes)
}
class MuxCatalogGuardExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun commit()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setSection(name: rust2.std.Str, value: moq.Json)
	fun removeSection(name: rust2.std.Str): moq.Json?
	val videoGet: moq.HangCatalogVideo
	fun videoSet(value: moq.HangCatalogVideo)
	val audioGet: moq.HangCatalogAudio
	fun audioSet(value: moq.HangCatalogAudio)
	val syncGet: moq.HangCatalogTimeline
	fun syncSet(value: moq.HangCatalogTimeline)
	val textGet: moq.HangCatalogText
	fun textSet(value: moq.HangCatalogText)
	val jsonGet: moq.HangCatalogJson
	fun jsonSet(value: moq.HangCatalogJson)
	val binaryGet: moq.HangCatalogBinary
	fun binarySet(value: moq.HangCatalogBinary)
	val statsGet: moq.HangCatalogStats?
	fun statsSet(value: moq.HangCatalogStats?)
	val echoGet: moq.HangCatalogEcho?
	fun echoSet(value: moq.HangCatalogEcho?)
	val includeGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogInclude>>
	fun includeSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogInclude>>)
	val extGet: moq.HangCatalog_Extra_
	fun extSet(value: moq.HangCatalog_Extra_)
	val skippedGet: moq.HangCatalogSkipped
	fun skippedSet(value: moq.HangCatalogSkipped)
	@kotlin.jvm.Throws(HangErrorException::class) fun checkRenditions()
	fun withoutExt(): moq.HangCatalog
	@kotlin.jvm.Throws(HangErrorException::class) fun toJson(): rust2.std.Str
	@kotlin.jvm.Throws(HangErrorException::class) fun toVec(): rust2.std.Bytes
	@kotlin.jvm.Throws(HangErrorException::class) fun toWriter(writer: rust2.std.Bytes)
}
class MuxCatalogGuardExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun commit()
	val videoGet: moq.HangCatalogVideo
	fun videoSet(value: moq.HangCatalogVideo)
	val audioGet: moq.HangCatalogAudio
	fun audioSet(value: moq.HangCatalogAudio)
	val syncGet: moq.HangCatalogTimeline
	fun syncSet(value: moq.HangCatalogTimeline)
	val textGet: moq.HangCatalogText
	fun textSet(value: moq.HangCatalogText)
	val jsonGet: moq.HangCatalogJson
	fun jsonSet(value: moq.HangCatalogJson)
	val binaryGet: moq.HangCatalogBinary
	fun binarySet(value: moq.HangCatalogBinary)
	val statsGet: moq.HangCatalogStats?
	fun statsSet(value: moq.HangCatalogStats?)
	val echoGet: moq.HangCatalogEcho?
	fun echoSet(value: moq.HangCatalogEcho?)
	val includeGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogInclude>>
	fun includeSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogInclude>>)
	val extGet: moq.MuxContainerTsExt
	fun extSet(value: moq.MuxContainerTsExt)
	val skippedGet: moq.HangCatalogSkipped
	fun skippedSet(value: moq.HangCatalogSkipped)
	@kotlin.jvm.Throws(HangErrorException::class) fun checkRenditions()
	fun withoutExt(): moq.HangCatalog
	@kotlin.jvm.Throws(HangErrorException::class) fun toJson(): rust2.std.Str
	@kotlin.jvm.Throws(HangErrorException::class) fun toVec(): rust2.std.Bytes
	@kotlin.jvm.Throws(HangErrorException::class) fun toWriter(writer: rust2.std.Bytes)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogProducerRef {
	fun clone(): MuxCatalogProducer
	fun trackInfo(priority: kotlin.Byte): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun nextTimestamp(): moq.Timestamp
	fun snapshot(): moq.HangCatalog
	fun clock(): moq.MuxClock
	fun timebase(): moq.MuxCatalogTimebase
	fun reserve(): moq.MuxCatalogReserved
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerRawWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireJsonConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerHangWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerHangWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireVideoConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireAudioConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireTextConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerCtsWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerCtsWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerFmp4WireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerFmp4WireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerLegacyWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerLegacyWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerLocWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerLocWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerRawWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerRawWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerRawWireTextConfig
	fun stats(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonSnapshotConfig(track: moq.TrackProducer, config: moq.MuxJsonConfig, options: moq.MuxJsonOptions): moq.MuxJsonSnapshotJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonSnapshotJsonConfig(track: moq.TrackProducer, config: moq.HangCatalogJsonConfig, options: moq.MuxJsonOptions): moq.MuxJsonSnapshotJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonStreamConfig(track: moq.TrackProducer, config: moq.MuxJsonConfig): moq.MuxJsonStreamJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonStreamJsonConfig(track: moq.TrackProducer, config: moq.HangCatalogJsonConfig): moq.MuxJsonStreamJson
	@kotlin.jvm.Throws(ErrorException::class) fun consume(): moq.MuxCatalogHangConsumer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogProducerRefMut : MuxCatalogProducerRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun mutate(f: (moq.HangCatalog) -> kotlin.Unit, timestamp: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish()
}
class BorrowedMuxCatalogProducer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogProducerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogProducerRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(timestamp: moq.Timestamp): moq.MuxCatalogGuard
	fun isClaimedJsonConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedBinaryConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedVideoConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedAudioConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedTextConfig(name: rust2.std.Str): kotlin.Boolean
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducerRefMut, config: moq.MuxCatalogConfig): moq.MuxCatalogProducer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogProducerExtraRef {
	fun clone(): MuxCatalogProducerExtra
	fun trackInfo(priority: kotlin.Byte): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun nextTimestamp(): moq.Timestamp
	fun snapshot(): moq.HangCatalog_Extra
	fun clock(): moq.MuxClock
	fun timebase(): moq.MuxCatalogTimebaseExtra
	fun reserve(): moq.MuxCatalogReservedExtra
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerRawWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireJsonConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerHangWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerHangWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireVideoConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireAudioConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireTextConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerCtsWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerCtsWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerFmp4WireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerFmp4WireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerLegacyWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerLegacyWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerLocWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerLocWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerRawWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerRawWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerRawWireTextConfig
	fun stats(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonSnapshotConfig(track: moq.TrackProducer, config: moq.MuxJsonConfig, options: moq.MuxJsonOptions): moq.MuxJsonSnapshotJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonSnapshotJsonConfig(track: moq.TrackProducer, config: moq.HangCatalogJsonConfig, options: moq.MuxJsonOptions): moq.MuxJsonSnapshotJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonStreamConfig(track: moq.TrackProducer, config: moq.MuxJsonConfig): moq.MuxJsonStreamJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonStreamJsonConfig(track: moq.TrackProducer, config: moq.HangCatalogJsonConfig): moq.MuxJsonStreamJson
	@kotlin.jvm.Throws(ErrorException::class) fun consume(): moq.MuxCatalogHangConsumerExtra
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogProducerExtraRefMut : MuxCatalogProducerExtraRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun mutate(f: (moq.HangCatalog_Extra) -> kotlin.Unit, timestamp: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish()
}
class BorrowedMuxCatalogProducerExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogProducerExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogProducerExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogProducerExtraRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(timestamp: moq.Timestamp): moq.MuxCatalogGuardExtra
	fun isClaimedJsonConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedBinaryConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedVideoConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedAudioConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedTextConfig(name: rust2.std.Str): kotlin.Boolean
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducerRefMut, config: moq.MuxCatalogConfigExtra): moq.MuxCatalogProducerExtra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogProducerExtRef {
	fun clone(): MuxCatalogProducerExt
	fun trackInfo(priority: kotlin.Byte): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun nextTimestamp(): moq.Timestamp
	fun snapshot(): moq.HangCatalogExt
	fun clock(): moq.MuxClock
	fun timebase(): moq.MuxCatalogTimebaseExt
	fun reserve(): moq.MuxCatalogReservedExt
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerRawWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireJsonConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerHangWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerHangWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireVideoConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireAudioConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireTextConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerCtsWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerCtsWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerFmp4WireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerFmp4WireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerLegacyWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerLegacyWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerLocWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerLocWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerRawWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerRawWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerRawWireTextConfig
	fun stats(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonSnapshotConfig(track: moq.TrackProducer, config: moq.MuxJsonConfig, options: moq.MuxJsonOptions): moq.MuxJsonSnapshotJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonSnapshotJsonConfig(track: moq.TrackProducer, config: moq.HangCatalogJsonConfig, options: moq.MuxJsonOptions): moq.MuxJsonSnapshotJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonStreamConfig(track: moq.TrackProducer, config: moq.MuxJsonConfig): moq.MuxJsonStreamJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonStreamJsonConfig(track: moq.TrackProducer, config: moq.HangCatalogJsonConfig): moq.MuxJsonStreamJson
	@kotlin.jvm.Throws(ErrorException::class) fun consume(): moq.MuxCatalogHangConsumerExt
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogProducerExtRefMut : MuxCatalogProducerExtRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun mutate(f: (moq.HangCatalogExt) -> kotlin.Unit, timestamp: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish()
}
class BorrowedMuxCatalogProducerExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogProducerExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogProducerExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogProducerExtRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(timestamp: moq.Timestamp): moq.MuxCatalogGuardExt
	fun isClaimedJsonConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedBinaryConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedVideoConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedAudioConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedTextConfig(name: rust2.std.Str): kotlin.Boolean
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducerRefMut, config: moq.MuxCatalogConfigExt): moq.MuxCatalogProducerExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogTimebaseRef {
	fun clone(): MuxCatalogTimebase
	@kotlin.jvm.JvmName("place-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun place(pts: moq.Timestamp, wall: moq.ClockWall)
	@kotlin.jvm.JvmName("place") @kotlin.jvm.Throws(MuxErrorException::class) fun `place-java`(_0: moq.Timestamp, _1: moq.ClockWall?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun shift(pts: moq.Timestamp): moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogTimebaseRefMut : MuxCatalogTimebaseRef {}
class BorrowedMuxCatalogTimebase internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogTimebaseMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogTimebase internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogTimebaseRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogTimebaseExtraRef {
	fun clone(): MuxCatalogTimebaseExtra
	@kotlin.jvm.JvmName("place-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun place(pts: moq.Timestamp, wall: moq.ClockWall)
	@kotlin.jvm.JvmName("place") @kotlin.jvm.Throws(MuxErrorException::class) fun `place-java`(_0: moq.Timestamp, _1: moq.ClockWall?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun shift(pts: moq.Timestamp): moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogTimebaseExtraRefMut : MuxCatalogTimebaseExtraRef {}
class BorrowedMuxCatalogTimebaseExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogTimebaseExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogTimebaseExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogTimebaseExtraRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogTimebaseExtRef {
	fun clone(): MuxCatalogTimebaseExt
	@kotlin.jvm.JvmName("place-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun place(pts: moq.Timestamp, wall: moq.ClockWall)
	@kotlin.jvm.JvmName("place") @kotlin.jvm.Throws(MuxErrorException::class) fun `place-java`(_0: moq.Timestamp, _1: moq.ClockWall?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun shift(pts: moq.Timestamp): moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogTimebaseExtRefMut : MuxCatalogTimebaseExtRef {}
class BorrowedMuxCatalogTimebaseExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogTimebaseExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogTimebaseExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogTimebaseExtRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogReservedRef {
	fun clone(): MuxCatalogReserved
	fun trackInfo(priority: kotlin.Byte): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerRawWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireJsonConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerHangWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerHangWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireVideoConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireAudioConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireTextConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerCtsWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerCtsWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerFmp4WireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerFmp4WireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerLegacyWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerLegacyWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerLocWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerLocWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerRawWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerRawWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerRawWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogReservedRefMut : MuxCatalogReservedRef {}
class BorrowedMuxCatalogReserved internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogReservedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogReserved internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogReservedRefMut {
	override fun close()
	fun withInterval(interval: rust2.std.Duration?): moq.MuxCatalogReserved
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogReservedExtraRef {
	fun clone(): MuxCatalogReservedExtra
	fun trackInfo(priority: kotlin.Byte): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerRawWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireJsonConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerHangWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerHangWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireVideoConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireAudioConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireTextConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerCtsWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerCtsWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerFmp4WireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerFmp4WireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerLegacyWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerLegacyWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerLocWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerLocWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerRawWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerRawWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerRawWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogReservedExtraRefMut : MuxCatalogReservedExtraRef {}
class BorrowedMuxCatalogReservedExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogReservedExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogReservedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogReservedExtraRefMut {
	override fun close()
	fun withInterval(interval: rust2.std.Duration?): moq.MuxCatalogReservedExtra
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogReservedExtRef {
	fun clone(): MuxCatalogReservedExt
	fun trackInfo(priority: kotlin.Byte): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun videoRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun audioRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textHangWire(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textCtsWire(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textFmp4Wire(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textLegacyWire(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textLocWire(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun textRawWire(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerRawWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireJsonConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerHangWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerHangWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireVideoConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireAudioConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackHangWireTextConfig(track: moq.TrackProducer, container: moq.MuxCatalogHangWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerCtsWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerCtsWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackCtsWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerCtsWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerFmp4WireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerFmp4WireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackFmp4WireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerLegacyWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerLegacyWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLegacyWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerLocWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerLocWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackLocWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerLocWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireJsonConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogJsonConfig?): moq.MuxContainerProducerRawWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireBinaryConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogBinaryConfig?): moq.MuxContainerProducerRawWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireVideoConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogVideoConfig?): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireAudioConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogAudioConfig?): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun trackRawWireTextConfig(track: moq.TrackProducer, container: moq.MuxContainerRawWire, config: moq.HangCatalogTextConfig?): moq.MuxContainerProducerRawWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogReservedExtRefMut : MuxCatalogReservedExtRef {}
class BorrowedMuxCatalogReservedExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogReservedExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogReservedExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogReservedExtRefMut {
	override fun close()
	fun withInterval(interval: rust2.std.Duration?): moq.MuxCatalogReservedExt
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogVideoHintRef {
	fun clone(): MuxCatalogVideoHint
	@get:kotlin.jvm.JvmName("getCodedWidthGet") val codedWidthGet: kotlin.UInt?
	@get:kotlin.jvm.JvmName("getCodedHeightGet") val codedHeightGet: kotlin.UInt?
	@get:kotlin.jvm.JvmName("getDisplayAspectWidthGet") val displayAspectWidthGet: kotlin.UInt?
	@get:kotlin.jvm.JvmName("getDisplayAspectHeightGet") val displayAspectHeightGet: kotlin.UInt?
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	val framerateGet: kotlin.Double?
	@get:kotlin.jvm.JvmName("getReorderGet") val reorderGet: kotlin.UByte?
	val optimizeForLatencyGet: kotlin.Boolean?
	val jitterGet: rust2.std.Duration?
	val delayGet: rust2.std.Duration?
	val containerGet: moq.BorrowedHangCatalogContainer
	val preferenceGet: kotlin.Int
	fun apply(config: moq.HangCatalogVideoConfigRefMut)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogVideoHintRefMut : MuxCatalogVideoHintRef {
	fun codecSet(value: moq.HangCatalogVideoCodec?)
	@kotlin.jvm.JvmName("codedWidthSet") fun codedWidthSet(value: kotlin.UInt?)
	@kotlin.jvm.JvmName("codedHeightSet") fun codedHeightSet(value: kotlin.UInt?)
	@kotlin.jvm.JvmName("displayAspectWidthSet") fun displayAspectWidthSet(value: kotlin.UInt?)
	@kotlin.jvm.JvmName("displayAspectHeightSet") fun displayAspectHeightSet(value: kotlin.UInt?)
	fun colorSet(value: moq.HangCatalogColor?)
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	fun framerateSet(value: kotlin.Double?)
	@kotlin.jvm.JvmName("reorderSet") fun reorderSet(value: kotlin.UByte?)
	fun optimizeForLatencySet(value: kotlin.Boolean?)
	fun jitterSet(value: rust2.std.Duration?)
	fun delaySet(value: rust2.std.Duration?)
	fun containerSet(value: moq.HangCatalogContainer)
	fun preferenceSet(value: kotlin.Int)
}
class BorrowedMuxCatalogVideoHint internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogVideoHintMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogVideoHint internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogVideoHintRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val codecGet: moq.HangCatalogVideoCodec?
	val colorGet: moq.HangCatalogColor?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCatalogVideoHint
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerReadRef {
	fun clone(): MuxContainerRead
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerReadRefMut : MuxContainerReadRef {}
class BorrowedMuxContainerRead internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerReadMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerRead internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerReadRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerConsumerHangWireRef {
	@kotlin.jvm.JvmName("arrival") fun arrival(): moq.ClockInstant?
	@kotlin.jvm.JvmName("backlog") fun backlog(): moq.ClockInstant?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerConsumerHangWireRefMut : MuxContainerConsumerHangWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerRead?
	fun setDelay(delay: moq.MuxContainerDelay)
}
class BorrowedMuxContainerConsumerHangWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerConsumerHangWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerConsumerHangWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerConsumerHangWireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber, format: moq.MuxCatalogHangWire): moq.MuxContainerConsumerHangWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerConsumerCtsWireRef {
	@kotlin.jvm.JvmName("arrival") fun arrival(): moq.ClockInstant?
	@kotlin.jvm.JvmName("backlog") fun backlog(): moq.ClockInstant?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerConsumerCtsWireRefMut : MuxContainerConsumerCtsWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerRead?
	fun setDelay(delay: moq.MuxContainerDelay)
}
class BorrowedMuxContainerConsumerCtsWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerConsumerCtsWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerConsumerCtsWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerConsumerCtsWireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber, format: moq.MuxContainerCtsWire): moq.MuxContainerConsumerCtsWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerConsumerFmp4WireRef {
	@kotlin.jvm.JvmName("arrival") fun arrival(): moq.ClockInstant?
	@kotlin.jvm.JvmName("backlog") fun backlog(): moq.ClockInstant?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerConsumerFmp4WireRefMut : MuxContainerConsumerFmp4WireRef {
	@kotlin.jvm.Throws(MuxContainerFmp4ErrorException::class) suspend fun read(): moq.MuxContainerRead?
	fun setDelay(delay: moq.MuxContainerDelay)
}
class BorrowedMuxContainerConsumerFmp4Wire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerConsumerFmp4WireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerConsumerFmp4Wire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerConsumerFmp4WireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber, format: moq.MuxContainerFmp4Wire): moq.MuxContainerConsumerFmp4Wire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerConsumerLegacyWireRef {
	@kotlin.jvm.JvmName("arrival") fun arrival(): moq.ClockInstant?
	@kotlin.jvm.JvmName("backlog") fun backlog(): moq.ClockInstant?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerConsumerLegacyWireRefMut : MuxContainerConsumerLegacyWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerRead?
	fun setDelay(delay: moq.MuxContainerDelay)
}
class BorrowedMuxContainerConsumerLegacyWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerConsumerLegacyWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerConsumerLegacyWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerConsumerLegacyWireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber, format: moq.MuxContainerLegacyWire): moq.MuxContainerConsumerLegacyWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerConsumerLocWireRef {
	@kotlin.jvm.JvmName("arrival") fun arrival(): moq.ClockInstant?
	@kotlin.jvm.JvmName("backlog") fun backlog(): moq.ClockInstant?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerConsumerLocWireRefMut : MuxContainerConsumerLocWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerRead?
	fun setDelay(delay: moq.MuxContainerDelay)
}
class BorrowedMuxContainerConsumerLocWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerConsumerLocWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerConsumerLocWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerConsumerLocWireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber, format: moq.MuxContainerLocWire): moq.MuxContainerConsumerLocWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerConsumerRawWireRef {
	@kotlin.jvm.JvmName("arrival") fun arrival(): moq.ClockInstant?
	@kotlin.jvm.JvmName("backlog") fun backlog(): moq.ClockInstant?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerConsumerRawWireRefMut : MuxContainerConsumerRawWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerRead?
	fun setDelay(delay: moq.MuxContainerDelay)
}
class BorrowedMuxContainerConsumerRawWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerConsumerRawWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerConsumerRawWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerConsumerRawWireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber, format: moq.MuxContainerRawWire): moq.MuxContainerConsumerRawWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerGroupConsumerHangWireRef {
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerGroupConsumerHangWireRefMut : MuxContainerGroupConsumerHangWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerFrame?
}
class BorrowedMuxContainerGroupConsumerHangWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerGroupConsumerHangWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerGroupConsumerHangWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerGroupConsumerHangWireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(group: moq.GroupConsumer, format: moq.MuxCatalogHangWire): moq.MuxContainerGroupConsumerHangWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerGroupConsumerCtsWireRef {
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerGroupConsumerCtsWireRefMut : MuxContainerGroupConsumerCtsWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerFrame?
}
class BorrowedMuxContainerGroupConsumerCtsWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerGroupConsumerCtsWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerGroupConsumerCtsWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerGroupConsumerCtsWireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(group: moq.GroupConsumer, format: moq.MuxContainerCtsWire): moq.MuxContainerGroupConsumerCtsWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerGroupConsumerFmp4WireRef {
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerGroupConsumerFmp4WireRefMut : MuxContainerGroupConsumerFmp4WireRef {
	@kotlin.jvm.Throws(MuxContainerFmp4ErrorException::class) suspend fun read(): moq.MuxContainerFrame?
}
class BorrowedMuxContainerGroupConsumerFmp4Wire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerGroupConsumerFmp4WireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerGroupConsumerFmp4Wire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerGroupConsumerFmp4WireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(group: moq.GroupConsumer, format: moq.MuxContainerFmp4Wire): moq.MuxContainerGroupConsumerFmp4Wire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerGroupConsumerLegacyWireRef {
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerGroupConsumerLegacyWireRefMut : MuxContainerGroupConsumerLegacyWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerFrame?
}
class BorrowedMuxContainerGroupConsumerLegacyWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerGroupConsumerLegacyWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerGroupConsumerLegacyWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerGroupConsumerLegacyWireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(group: moq.GroupConsumer, format: moq.MuxContainerLegacyWire): moq.MuxContainerGroupConsumerLegacyWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerGroupConsumerLocWireRef {
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerGroupConsumerLocWireRefMut : MuxContainerGroupConsumerLocWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerFrame?
}
class BorrowedMuxContainerGroupConsumerLocWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerGroupConsumerLocWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerGroupConsumerLocWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerGroupConsumerLocWireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(group: moq.GroupConsumer, format: moq.MuxContainerLocWire): moq.MuxContainerGroupConsumerLocWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerGroupConsumerRawWireRef {
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerGroupConsumerRawWireRefMut : MuxContainerGroupConsumerRawWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerFrame?
}
class BorrowedMuxContainerGroupConsumerRawWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerGroupConsumerRawWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerGroupConsumerRawWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerGroupConsumerRawWireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(group: moq.GroupConsumer, format: moq.MuxContainerRawWire): moq.MuxContainerGroupConsumerRawWire
	}
}
class MuxContainerJoin internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerJoin
	fun fill(start: moq.Timestamp, end: moq.Timestamp): moq.Timestamp?
	fun opens(start: moq.Timestamp): kotlin.Boolean
	fun full(start: moq.Timestamp, end: moq.Timestamp): kotlin.Boolean
	fun reset()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerJoin
		@kotlin.jvm.JvmStatic val DEFAULT: rust2.std.Duration
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(span: rust2.std.Duration): moq.MuxContainerJoin
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedHangWireAudioConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedHangWireAudioConfigRefMut : MuxContainerFinishedHangWireAudioConfigRef {}
class BorrowedMuxContainerFinishedHangWireAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedHangWireAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedHangWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedHangWireAudioConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedHangWireBinaryConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedHangWireBinaryConfigRefMut : MuxContainerFinishedHangWireBinaryConfigRef {}
class BorrowedMuxContainerFinishedHangWireBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedHangWireBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedHangWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedHangWireBinaryConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedHangWireJsonConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedHangWireJsonConfigRefMut : MuxContainerFinishedHangWireJsonConfigRef {}
class BorrowedMuxContainerFinishedHangWireJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedHangWireJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedHangWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedHangWireJsonConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedHangWireTextConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedHangWireTextConfigRefMut : MuxContainerFinishedHangWireTextConfigRef {}
class BorrowedMuxContainerFinishedHangWireTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedHangWireTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedHangWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedHangWireTextConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedHangWireVideoConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedHangWireVideoConfigRefMut : MuxContainerFinishedHangWireVideoConfigRef {}
class BorrowedMuxContainerFinishedHangWireVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedHangWireVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedHangWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedHangWireVideoConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedHangWireRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedHangWireRefMut : MuxContainerFinishedHangWireRef {}
class BorrowedMuxContainerFinishedHangWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedHangWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedHangWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedHangWireRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedCtsWireAudioConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedCtsWireAudioConfigRefMut : MuxContainerFinishedCtsWireAudioConfigRef {}
class BorrowedMuxContainerFinishedCtsWireAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedCtsWireAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedCtsWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedCtsWireAudioConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedCtsWireBinaryConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedCtsWireBinaryConfigRefMut : MuxContainerFinishedCtsWireBinaryConfigRef {}
class BorrowedMuxContainerFinishedCtsWireBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedCtsWireBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedCtsWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedCtsWireBinaryConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedCtsWireJsonConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedCtsWireJsonConfigRefMut : MuxContainerFinishedCtsWireJsonConfigRef {}
class BorrowedMuxContainerFinishedCtsWireJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedCtsWireJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedCtsWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedCtsWireJsonConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedCtsWireTextConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedCtsWireTextConfigRefMut : MuxContainerFinishedCtsWireTextConfigRef {}
class BorrowedMuxContainerFinishedCtsWireTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedCtsWireTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedCtsWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedCtsWireTextConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedCtsWireVideoConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedCtsWireVideoConfigRefMut : MuxContainerFinishedCtsWireVideoConfigRef {}
class BorrowedMuxContainerFinishedCtsWireVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedCtsWireVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedCtsWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedCtsWireVideoConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedCtsWireRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedCtsWireRefMut : MuxContainerFinishedCtsWireRef {}
class BorrowedMuxContainerFinishedCtsWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedCtsWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedCtsWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedCtsWireRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedFmp4WireAudioConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedFmp4WireAudioConfigRefMut : MuxContainerFinishedFmp4WireAudioConfigRef {}
class BorrowedMuxContainerFinishedFmp4WireAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedFmp4WireAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedFmp4WireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedFmp4WireAudioConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedFmp4WireBinaryConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedFmp4WireBinaryConfigRefMut : MuxContainerFinishedFmp4WireBinaryConfigRef {}
class BorrowedMuxContainerFinishedFmp4WireBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedFmp4WireBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedFmp4WireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedFmp4WireBinaryConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedFmp4WireJsonConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedFmp4WireJsonConfigRefMut : MuxContainerFinishedFmp4WireJsonConfigRef {}
class BorrowedMuxContainerFinishedFmp4WireJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedFmp4WireJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedFmp4WireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedFmp4WireJsonConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedFmp4WireTextConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedFmp4WireTextConfigRefMut : MuxContainerFinishedFmp4WireTextConfigRef {}
class BorrowedMuxContainerFinishedFmp4WireTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedFmp4WireTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedFmp4WireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedFmp4WireTextConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedFmp4WireVideoConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedFmp4WireVideoConfigRefMut : MuxContainerFinishedFmp4WireVideoConfigRef {}
class BorrowedMuxContainerFinishedFmp4WireVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedFmp4WireVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedFmp4WireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedFmp4WireVideoConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedFmp4WireRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedFmp4WireRefMut : MuxContainerFinishedFmp4WireRef {}
class BorrowedMuxContainerFinishedFmp4Wire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedFmp4WireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedFmp4Wire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedFmp4WireRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLegacyWireAudioConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLegacyWireAudioConfigRefMut : MuxContainerFinishedLegacyWireAudioConfigRef {}
class BorrowedMuxContainerFinishedLegacyWireAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedLegacyWireAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedLegacyWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedLegacyWireAudioConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLegacyWireBinaryConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLegacyWireBinaryConfigRefMut : MuxContainerFinishedLegacyWireBinaryConfigRef {}
class BorrowedMuxContainerFinishedLegacyWireBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedLegacyWireBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedLegacyWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedLegacyWireBinaryConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLegacyWireJsonConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLegacyWireJsonConfigRefMut : MuxContainerFinishedLegacyWireJsonConfigRef {}
class BorrowedMuxContainerFinishedLegacyWireJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedLegacyWireJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedLegacyWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedLegacyWireJsonConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLegacyWireTextConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLegacyWireTextConfigRefMut : MuxContainerFinishedLegacyWireTextConfigRef {}
class BorrowedMuxContainerFinishedLegacyWireTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedLegacyWireTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedLegacyWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedLegacyWireTextConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLegacyWireVideoConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLegacyWireVideoConfigRefMut : MuxContainerFinishedLegacyWireVideoConfigRef {}
class BorrowedMuxContainerFinishedLegacyWireVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedLegacyWireVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedLegacyWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedLegacyWireVideoConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLegacyWireRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLegacyWireRefMut : MuxContainerFinishedLegacyWireRef {}
class BorrowedMuxContainerFinishedLegacyWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedLegacyWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedLegacyWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedLegacyWireRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLocWireAudioConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLocWireAudioConfigRefMut : MuxContainerFinishedLocWireAudioConfigRef {}
class BorrowedMuxContainerFinishedLocWireAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedLocWireAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedLocWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedLocWireAudioConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLocWireBinaryConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLocWireBinaryConfigRefMut : MuxContainerFinishedLocWireBinaryConfigRef {}
class BorrowedMuxContainerFinishedLocWireBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedLocWireBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedLocWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedLocWireBinaryConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLocWireJsonConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLocWireJsonConfigRefMut : MuxContainerFinishedLocWireJsonConfigRef {}
class BorrowedMuxContainerFinishedLocWireJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedLocWireJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedLocWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedLocWireJsonConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLocWireTextConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLocWireTextConfigRefMut : MuxContainerFinishedLocWireTextConfigRef {}
class BorrowedMuxContainerFinishedLocWireTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedLocWireTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedLocWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedLocWireTextConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLocWireVideoConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLocWireVideoConfigRefMut : MuxContainerFinishedLocWireVideoConfigRef {}
class BorrowedMuxContainerFinishedLocWireVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedLocWireVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedLocWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedLocWireVideoConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLocWireRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedLocWireRefMut : MuxContainerFinishedLocWireRef {}
class BorrowedMuxContainerFinishedLocWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedLocWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedLocWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedLocWireRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedRawWireAudioConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedRawWireAudioConfigRefMut : MuxContainerFinishedRawWireAudioConfigRef {}
class BorrowedMuxContainerFinishedRawWireAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedRawWireAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedRawWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedRawWireAudioConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedRawWireBinaryConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedRawWireBinaryConfigRefMut : MuxContainerFinishedRawWireBinaryConfigRef {}
class BorrowedMuxContainerFinishedRawWireBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedRawWireBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedRawWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedRawWireBinaryConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedRawWireJsonConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedRawWireJsonConfigRefMut : MuxContainerFinishedRawWireJsonConfigRef {}
class BorrowedMuxContainerFinishedRawWireJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedRawWireJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedRawWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedRawWireJsonConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedRawWireTextConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedRawWireTextConfigRefMut : MuxContainerFinishedRawWireTextConfigRef {}
class BorrowedMuxContainerFinishedRawWireTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedRawWireTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedRawWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedRawWireTextConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedRawWireVideoConfigRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedRawWireVideoConfigRefMut : MuxContainerFinishedRawWireVideoConfigRef {}
class BorrowedMuxContainerFinishedRawWireVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedRawWireVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedRawWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedRawWireVideoConfigRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedRawWireRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun info(): moq.BorrowedTrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFinishedRawWireRefMut : MuxContainerFinishedRawWireRef {}
class BorrowedMuxContainerFinishedRawWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFinishedRawWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFinishedRawWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFinishedRawWireRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxContainerGuardUnit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun commit()
}
class MuxContainerGuardAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun commit()
	val broadcastGet: moq.PathRelative?
	fun broadcastSet(value: moq.PathRelative?)
	val trackGet: rust2.std.Str?
	fun trackSet(value: rust2.std.Str?)
	val labelGet: rust2.std.Str?
	fun labelSet(value: rust2.std.Str?)
	val codecGet: moq.HangCatalogAudioCodec
	fun codecSet(value: moq.HangCatalogAudioCodec)
	@get:kotlin.jvm.JvmName("getSampleRateGet") val sampleRateGet: kotlin.UInt
	@kotlin.jvm.JvmName("sampleRateSet") fun sampleRateSet(value: kotlin.UInt)
	@get:kotlin.jvm.JvmName("getChannelCountGet") val channelCountGet: kotlin.UInt
	@kotlin.jvm.JvmName("channelCountSet") fun channelCountSet(value: kotlin.UInt)
	val layoutGet: moq.HangCatalogAudioLayout?
	fun layoutSet(value: moq.HangCatalogAudioLayout?)
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	val enabledGet: kotlin.Boolean
	fun enabledSet(value: kotlin.Boolean)
	val descriptionGet: rust2.std.Bytes?
	fun descriptionSet(value: rust2.std.Bytes?)
	val containerGet: moq.HangCatalogContainer
	fun containerSet(value: moq.HangCatalogContainer)
	val jitterGet: rust2.std.Duration?
	fun jitterSet(value: rust2.std.Duration?)
	val warmupGet: rust2.std.Duration?
	fun warmupSet(value: rust2.std.Duration?)
	val delayGet: rust2.std.Duration?
	fun delaySet(value: rust2.std.Duration?)
	fun sameIdentity(other: moq.HangCatalogAudioConfigRef): kotlin.Boolean
}
class MuxContainerGuardBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun commit()
	val broadcastGet: moq.PathRelative?
	fun broadcastSet(value: moq.PathRelative?)
	val trackGet: rust2.std.Str?
	fun trackSet(value: rust2.std.Str?)
	val modeGet: moq.HangCatalogMode
	fun modeSet(value: moq.HangCatalogMode)
	val mimeGet: rust2.std.Str?
	fun mimeSet(value: rust2.std.Str?)
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	val jitterGet: rust2.std.Duration?
	fun jitterSet(value: rust2.std.Duration?)
	val delayGet: rust2.std.Duration?
	fun delaySet(value: rust2.std.Duration?)
	val extraGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.Json>>
	fun extraSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.Json>>)
}
class MuxContainerGuardJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun commit()
	val broadcastGet: moq.PathRelative?
	fun broadcastSet(value: moq.PathRelative?)
	val trackGet: rust2.std.Str?
	fun trackSet(value: rust2.std.Str?)
	val modeGet: moq.HangCatalogMode
	fun modeSet(value: moq.HangCatalogMode)
	val schemaGet: rust2.std.Str?
	fun schemaSet(value: rust2.std.Str?)
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	val jitterGet: rust2.std.Duration?
	fun jitterSet(value: rust2.std.Duration?)
	val delayGet: rust2.std.Duration?
	fun delaySet(value: rust2.std.Duration?)
	val extraGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.Json>>
	fun extraSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.Json>>)
}
class MuxContainerGuardTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun commit()
	val broadcastGet: moq.PathRelative?
	fun broadcastSet(value: moq.PathRelative?)
	val trackGet: rust2.std.Str?
	fun trackSet(value: rust2.std.Str?)
	val formatGet: moq.HangCatalogTextFormat
	fun formatSet(value: moq.HangCatalogTextFormat)
	val roleGet: moq.HangCatalogTextRole
	fun roleSet(value: moq.HangCatalogTextRole)
	val langGet: rust2.std.Str?
	fun langSet(value: rust2.std.Str?)
	val labelGet: rust2.std.Str?
	fun labelSet(value: rust2.std.Str?)
	val containerGet: moq.HangCatalogContainer
	fun containerSet(value: moq.HangCatalogContainer)
	val jitterGet: rust2.std.Duration?
	fun jitterSet(value: rust2.std.Duration?)
	val delayGet: rust2.std.Duration?
	fun delaySet(value: rust2.std.Duration?)
}
class MuxContainerGuardVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun commit()
	val broadcastGet: moq.PathRelative?
	fun broadcastSet(value: moq.PathRelative?)
	val trackGet: rust2.std.Str?
	fun trackSet(value: rust2.std.Str?)
	val labelGet: rust2.std.Str?
	fun labelSet(value: rust2.std.Str?)
	val codecGet: moq.HangCatalogVideoCodec
	fun codecSet(value: moq.HangCatalogVideoCodec)
	val descriptionGet: rust2.std.Bytes?
	fun descriptionSet(value: rust2.std.Bytes?)
	@get:kotlin.jvm.JvmName("getCodedWidthGet") val codedWidthGet: kotlin.UInt?
	@kotlin.jvm.JvmName("codedWidthSet") fun codedWidthSet(value: kotlin.UInt?)
	@get:kotlin.jvm.JvmName("getCodedHeightGet") val codedHeightGet: kotlin.UInt?
	@kotlin.jvm.JvmName("codedHeightSet") fun codedHeightSet(value: kotlin.UInt?)
	@get:kotlin.jvm.JvmName("getDisplayAspectWidthGet") val displayAspectWidthGet: kotlin.UInt?
	@kotlin.jvm.JvmName("displayAspectWidthSet") fun displayAspectWidthSet(value: kotlin.UInt?)
	@get:kotlin.jvm.JvmName("getDisplayAspectHeightGet") val displayAspectHeightGet: kotlin.UInt?
	@kotlin.jvm.JvmName("displayAspectHeightSet") fun displayAspectHeightSet(value: kotlin.UInt?)
	val colorGet: moq.HangCatalogColor?
	fun colorSet(value: moq.HangCatalogColor?)
	val projectionGet: moq.HangCatalogProjection?
	fun projectionSet(value: moq.HangCatalogProjection?)
	val stereoGet: moq.HangCatalogStereo?
	fun stereoSet(value: moq.HangCatalogStereo?)
	val interlacedGet: kotlin.Boolean
	fun interlacedSet(value: kotlin.Boolean)
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	val enabledGet: kotlin.Boolean
	fun enabledSet(value: kotlin.Boolean)
	val preferenceGet: kotlin.Int
	fun preferenceSet(value: kotlin.Int)
	val framerateGet: kotlin.Double?
	fun framerateSet(value: kotlin.Double?)
	@get:kotlin.jvm.JvmName("getReorderGet") val reorderGet: kotlin.UByte?
	@kotlin.jvm.JvmName("reorderSet") fun reorderSet(value: kotlin.UByte?)
	val optimizeForLatencyGet: kotlin.Boolean?
	fun optimizeForLatencySet(value: kotlin.Boolean?)
	val containerGet: moq.HangCatalogContainer
	fun containerSet(value: moq.HangCatalogContainer)
	val jitterGet: rust2.std.Duration?
	fun jitterSet(value: rust2.std.Duration?)
	val delayGet: rust2.std.Duration?
	fun delaySet(value: rust2.std.Duration?)
	fun sameIdentity(other: moq.HangCatalogVideoConfigRef): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerHangWireAudioConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerHangWireAudioConfigRefMut : MuxContainerProducerHangWireAudioConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogAudioConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerHangWireAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerHangWireAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerHangWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerHangWireAudioConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardAudioConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerHangWireAudioConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedHangWireAudioConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerHangWireBinaryConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerHangWireBinaryConfigRefMut : MuxContainerProducerHangWireBinaryConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogBinaryConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerHangWireBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerHangWireBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerHangWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerHangWireBinaryConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardBinaryConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerHangWireBinaryConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerHangWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedHangWireBinaryConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerHangWireJsonConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerHangWireJsonConfigRefMut : MuxContainerProducerHangWireJsonConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogJsonConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerHangWireJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerHangWireJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerHangWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerHangWireJsonConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardJsonConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerHangWireJsonConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerHangWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedHangWireJsonConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerHangWireTextConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerHangWireTextConfigRefMut : MuxContainerProducerHangWireTextConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogTextConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerHangWireTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerHangWireTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerHangWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerHangWireTextConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardTextConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerHangWireTextConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedHangWireTextConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerHangWireVideoConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerHangWireVideoConfigRefMut : MuxContainerProducerHangWireVideoConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogVideoConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerHangWireVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerHangWireVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerHangWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerHangWireVideoConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardVideoConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerHangWireVideoConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedHangWireVideoConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerHangWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerHangWireRefMut : MuxContainerProducerHangWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set()
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerHangWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerHangWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerHangWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerHangWireRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardUnit
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerHangWire
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerHangWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedHangWire
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackProducer, container: moq.MuxCatalogHangWire): moq.MuxContainerProducerHangWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerCtsWireAudioConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerCtsWireAudioConfigRefMut : MuxContainerProducerCtsWireAudioConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogAudioConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerCtsWireAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerCtsWireAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerCtsWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerCtsWireAudioConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardAudioConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerCtsWireAudioConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedCtsWireAudioConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerCtsWireBinaryConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerCtsWireBinaryConfigRefMut : MuxContainerProducerCtsWireBinaryConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogBinaryConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerCtsWireBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerCtsWireBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerCtsWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerCtsWireBinaryConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardBinaryConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerCtsWireBinaryConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerCtsWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedCtsWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedCtsWireBinaryConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerCtsWireJsonConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerCtsWireJsonConfigRefMut : MuxContainerProducerCtsWireJsonConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogJsonConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerCtsWireJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerCtsWireJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerCtsWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerCtsWireJsonConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardJsonConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerCtsWireJsonConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerCtsWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedCtsWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedCtsWireJsonConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerCtsWireTextConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerCtsWireTextConfigRefMut : MuxContainerProducerCtsWireTextConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogTextConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerCtsWireTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerCtsWireTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerCtsWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerCtsWireTextConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardTextConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerCtsWireTextConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedCtsWireTextConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerCtsWireVideoConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerCtsWireVideoConfigRefMut : MuxContainerProducerCtsWireVideoConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogVideoConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerCtsWireVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerCtsWireVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerCtsWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerCtsWireVideoConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardVideoConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerCtsWireVideoConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedCtsWireVideoConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerCtsWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerCtsWireRefMut : MuxContainerProducerCtsWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set()
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerCtsWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerCtsWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerCtsWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerCtsWireRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardUnit
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerCtsWire
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerCtsWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedCtsWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedCtsWire
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackProducer, container: moq.MuxContainerCtsWire): moq.MuxContainerProducerCtsWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerFmp4WireAudioConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerFmp4WireAudioConfigRefMut : MuxContainerProducerFmp4WireAudioConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogAudioConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerFmp4WireAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerFmp4WireAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerFmp4WireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerFmp4WireAudioConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardAudioConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerFmp4WireAudioConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedFmp4WireAudioConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerFmp4WireBinaryConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerFmp4WireBinaryConfigRefMut : MuxContainerProducerFmp4WireBinaryConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogBinaryConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerFmp4WireBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerFmp4WireBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerFmp4WireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerFmp4WireBinaryConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardBinaryConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerFmp4WireBinaryConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerFmp4WireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedFmp4WireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedFmp4WireBinaryConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerFmp4WireJsonConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerFmp4WireJsonConfigRefMut : MuxContainerProducerFmp4WireJsonConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogJsonConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerFmp4WireJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerFmp4WireJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerFmp4WireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerFmp4WireJsonConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardJsonConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerFmp4WireJsonConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerFmp4WireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedFmp4WireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedFmp4WireJsonConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerFmp4WireTextConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerFmp4WireTextConfigRefMut : MuxContainerProducerFmp4WireTextConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogTextConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerFmp4WireTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerFmp4WireTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerFmp4WireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerFmp4WireTextConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardTextConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerFmp4WireTextConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedFmp4WireTextConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerFmp4WireVideoConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerFmp4WireVideoConfigRefMut : MuxContainerProducerFmp4WireVideoConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogVideoConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerFmp4WireVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerFmp4WireVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerFmp4WireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerFmp4WireVideoConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardVideoConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerFmp4WireVideoConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedFmp4WireVideoConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerFmp4WireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerFmp4WireRefMut : MuxContainerProducerFmp4WireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set()
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerFmp4Wire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerFmp4WireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerFmp4Wire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerFmp4WireRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardUnit
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerFmp4Wire
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerFmp4Wire
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedFmp4Wire
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedFmp4Wire
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire): moq.MuxContainerProducerFmp4Wire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLegacyWireAudioConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLegacyWireAudioConfigRefMut : MuxContainerProducerLegacyWireAudioConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogAudioConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerLegacyWireAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerLegacyWireAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerLegacyWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerLegacyWireAudioConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardAudioConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLegacyWireAudioConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLegacyWireAudioConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLegacyWireBinaryConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLegacyWireBinaryConfigRefMut : MuxContainerProducerLegacyWireBinaryConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogBinaryConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerLegacyWireBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerLegacyWireBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerLegacyWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerLegacyWireBinaryConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardBinaryConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLegacyWireBinaryConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLegacyWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLegacyWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLegacyWireBinaryConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLegacyWireJsonConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLegacyWireJsonConfigRefMut : MuxContainerProducerLegacyWireJsonConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogJsonConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerLegacyWireJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerLegacyWireJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerLegacyWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerLegacyWireJsonConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardJsonConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLegacyWireJsonConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLegacyWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLegacyWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLegacyWireJsonConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLegacyWireTextConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLegacyWireTextConfigRefMut : MuxContainerProducerLegacyWireTextConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogTextConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerLegacyWireTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerLegacyWireTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerLegacyWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerLegacyWireTextConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardTextConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLegacyWireTextConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLegacyWireTextConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLegacyWireVideoConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLegacyWireVideoConfigRefMut : MuxContainerProducerLegacyWireVideoConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogVideoConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerLegacyWireVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerLegacyWireVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerLegacyWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerLegacyWireVideoConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardVideoConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLegacyWireVideoConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLegacyWireVideoConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLegacyWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLegacyWireRefMut : MuxContainerProducerLegacyWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set()
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerLegacyWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerLegacyWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerLegacyWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerLegacyWireRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardUnit
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLegacyWire
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLegacyWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLegacyWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLegacyWire
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire): moq.MuxContainerProducerLegacyWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLocWireAudioConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLocWireAudioConfigRefMut : MuxContainerProducerLocWireAudioConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogAudioConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerLocWireAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerLocWireAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerLocWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerLocWireAudioConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardAudioConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLocWireAudioConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLocWireAudioConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLocWireBinaryConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLocWireBinaryConfigRefMut : MuxContainerProducerLocWireBinaryConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogBinaryConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerLocWireBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerLocWireBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerLocWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerLocWireBinaryConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardBinaryConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLocWireBinaryConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLocWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLocWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLocWireBinaryConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLocWireJsonConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLocWireJsonConfigRefMut : MuxContainerProducerLocWireJsonConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogJsonConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerLocWireJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerLocWireJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerLocWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerLocWireJsonConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardJsonConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLocWireJsonConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLocWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLocWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLocWireJsonConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLocWireTextConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLocWireTextConfigRefMut : MuxContainerProducerLocWireTextConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogTextConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerLocWireTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerLocWireTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerLocWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerLocWireTextConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardTextConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLocWireTextConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLocWireTextConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLocWireVideoConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLocWireVideoConfigRefMut : MuxContainerProducerLocWireVideoConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogVideoConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerLocWireVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerLocWireVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerLocWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerLocWireVideoConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardVideoConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLocWireVideoConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLocWireVideoConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLocWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerLocWireRefMut : MuxContainerProducerLocWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set()
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerLocWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerLocWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerLocWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerLocWireRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardUnit
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLocWire
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLocWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLocWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLocWire
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackProducer, container: moq.MuxContainerLocWire): moq.MuxContainerProducerLocWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerRawWireAudioConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerRawWireAudioConfigRefMut : MuxContainerProducerRawWireAudioConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogAudioConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerRawWireAudioConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerRawWireAudioConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerRawWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerRawWireAudioConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardAudioConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerRawWireAudioConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedRawWireAudioConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerRawWireBinaryConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerRawWireBinaryConfigRefMut : MuxContainerProducerRawWireBinaryConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogBinaryConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerRawWireBinaryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerRawWireBinaryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerRawWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerRawWireBinaryConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardBinaryConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerRawWireBinaryConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerRawWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedRawWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedRawWireBinaryConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerRawWireJsonConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerRawWireJsonConfigRefMut : MuxContainerProducerRawWireJsonConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogJsonConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerRawWireJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerRawWireJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerRawWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerRawWireJsonConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardJsonConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerRawWireJsonConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerRawWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedRawWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedRawWireJsonConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerRawWireTextConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerRawWireTextConfigRefMut : MuxContainerProducerRawWireTextConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogTextConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerRawWireTextConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerRawWireTextConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerRawWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerRawWireTextConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardTextConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerRawWireTextConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerRawWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedRawWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedRawWireTextConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerRawWireVideoConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerRawWireVideoConfigRefMut : MuxContainerProducerRawWireVideoConfigRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogVideoConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerRawWireVideoConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerRawWireVideoConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerRawWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerRawWireVideoConfigRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardVideoConfig
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerRawWireVideoConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedRawWireVideoConfig
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerRawWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun needsKeyframe(): kotlin.Boolean
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
	fun track(): moq.BorrowedTrackProducer
	fun liveEdge(): moq.Timestamp?
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BorrowedBroadcastInfo
	fun info(): moq.BorrowedTrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducerRef): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerProducerRawWireRefMut : MuxContainerProducerRawWireRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun set()
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerProducerRawWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerProducerRawWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerProducerRawWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerProducerRawWireRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardUnit
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerRawWire
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerRawWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedRawWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedRawWire
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackProducer, container: moq.MuxContainerRawWire): moq.MuxContainerProducerRawWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxFollowIdentitiesRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxFollowIdentitiesRefMut : MuxFollowIdentitiesRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.BroadcastConsumer?
}
class BorrowedMuxFollowIdentities internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxFollowIdentitiesMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxFollowIdentities internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxFollowIdentitiesRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.BroadcastConsumer>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportDemuxerRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportDemuxerRefMut : MuxImportDemuxerRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut()
}
class BorrowedMuxImportDemuxer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportDemuxerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportDemuxer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportDemuxerRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxImportContainerFinished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReserved, init: moq.MuxImportContainerInitRef): moq.MuxImportDemuxer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportDemuxerExtraRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportDemuxerExtraRefMut : MuxImportDemuxerExtraRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut()
}
class BorrowedMuxImportDemuxerExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportDemuxerExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportDemuxerExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportDemuxerExtraRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxImportContainerFinishedExtra
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExtra, init: moq.MuxImportContainerInitExtraRef): moq.MuxImportDemuxerExtra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportDemuxerExtRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportDemuxerExtRefMut : MuxImportDemuxerExtRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut()
}
class BorrowedMuxImportDemuxerExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportDemuxerExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportDemuxerExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportDemuxerExtRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxImportContainerFinishedExt
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExt, init: moq.MuxImportContainerInitExtRef): moq.MuxImportDemuxerExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportAudioInitRef {
	fun clone(): MuxImportAudioInit
	val formatGet: moq.MuxImportAudioFormat
	val dataGet: BorrowedBytes
	val containerGet: moq.BorrowedHangCatalogContainer
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportAudioInitRefMut : MuxImportAudioInitRef {
	fun formatSet(value: moq.MuxImportAudioFormat)
	fun dataSet(value: rust2.std.Bytes)
	fun labelSet(value: rust2.std.Str?)
	fun containerSet(value: moq.HangCatalogContainer)
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
}
class BorrowedMuxImportAudioInit internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportAudioInitMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportAudioInit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportAudioInitRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val labelGet: rust2.std.Str?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(format: moq.MuxImportAudioFormat, data: rust2.std.Bytes): moq.MuxImportAudioInit
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportContainerInitRef {
	fun clone(): MuxImportContainerInit
	val formatGet: moq.MuxImportContainerFormat
	val dataGet: BorrowedBytes
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportContainerInitRefMut : MuxImportContainerInitRef {
	fun formatSet(value: moq.MuxImportContainerFormat)
	fun dataSet(value: rust2.std.Bytes)
	fun timebaseSet(value: moq.MuxCatalogTimebase?)
}
class BorrowedMuxImportContainerInit internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportContainerInitMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportContainerInit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportContainerInitRefMut {
	override fun close()
	fun debug(): kotlin.String
	val timebaseGet: moq.MuxCatalogTimebase?
	fun withTimebase(timebase: moq.MuxCatalogTimebase?): moq.MuxImportContainerInit
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(format: moq.MuxImportContainerFormat, data: rust2.std.Bytes): moq.MuxImportContainerInit
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportContainerInitExtraRef {
	fun clone(): MuxImportContainerInitExtra
	val formatGet: moq.MuxImportContainerFormat
	val dataGet: BorrowedBytes
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportContainerInitExtraRefMut : MuxImportContainerInitExtraRef {
	fun formatSet(value: moq.MuxImportContainerFormat)
	fun dataSet(value: rust2.std.Bytes)
	fun timebaseSet(value: moq.MuxCatalogTimebaseExtra?)
}
class BorrowedMuxImportContainerInitExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportContainerInitExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportContainerInitExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportContainerInitExtraRefMut {
	override fun close()
	fun debug(): kotlin.String
	val timebaseGet: moq.MuxCatalogTimebaseExtra?
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExtra?): moq.MuxImportContainerInitExtra
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(format: moq.MuxImportContainerFormat, data: rust2.std.Bytes): moq.MuxImportContainerInitExtra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportContainerInitExtRef {
	fun clone(): MuxImportContainerInitExt
	val formatGet: moq.MuxImportContainerFormat
	val dataGet: BorrowedBytes
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportContainerInitExtRefMut : MuxImportContainerInitExtRef {
	fun formatSet(value: moq.MuxImportContainerFormat)
	fun dataSet(value: rust2.std.Bytes)
	fun timebaseSet(value: moq.MuxCatalogTimebaseExt?)
}
class BorrowedMuxImportContainerInitExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportContainerInitExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportContainerInitExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportContainerInitExtRefMut {
	override fun close()
	fun debug(): kotlin.String
	val timebaseGet: moq.MuxCatalogTimebaseExt?
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExt?): moq.MuxImportContainerInitExt
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(format: moq.MuxImportContainerFormat, data: rust2.std.Bytes): moq.MuxImportContainerInitExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportVideoInitRef {
	fun clone(): MuxImportVideoInit
	val formatGet: moq.MuxImportVideoFormat
	val dataGet: BorrowedBytes
	val hintGet: moq.BorrowedMuxCatalogVideoHint
	val priorityGet: kotlin.Byte
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportVideoInitRefMut : MuxImportVideoInitRef {
	fun formatSet(value: moq.MuxImportVideoFormat)
	fun dataSet(value: rust2.std.Bytes)
	fun labelSet(value: rust2.std.Str?)
	fun hintSet(value: moq.MuxCatalogVideoHint)
	fun prioritySet(value: kotlin.Byte)
}
class BorrowedMuxImportVideoInit internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportVideoInitMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportVideoInit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportVideoInitRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val labelGet: rust2.std.Str?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(format: moq.MuxImportVideoFormat, data: rust2.std.Bytes): moq.MuxImportVideoInit
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportTrackRef {
	fun demand(): moq.TrackDemand
	fun name(): rust2.std.Str
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportTrackRefMut : MuxImportTrackRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
}
class BorrowedMuxImportTrack internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportTrackMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportTrack internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportTrackRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxImportTrackFinished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun audioExtra(request: moq.TrackRequest, reserved: moq.MuxCatalogReservedExtra, init: moq.MuxImportAudioInit): moq.MuxImportTrack
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun audioExt(request: moq.TrackRequest, reserved: moq.MuxCatalogReservedExt, init: moq.MuxImportAudioInit): moq.MuxImportTrack
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun audioUnit(request: moq.TrackRequest, reserved: moq.MuxCatalogReserved, init: moq.MuxImportAudioInit): moq.MuxImportTrack
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun videoExtra(request: moq.TrackRequest, reserved: moq.MuxCatalogReservedExtra, init: moq.MuxImportVideoInit): moq.MuxImportTrack
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun videoExt(request: moq.TrackRequest, reserved: moq.MuxCatalogReservedExt, init: moq.MuxImportVideoInit): moq.MuxImportTrack
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun videoUnit(request: moq.TrackRequest, reserved: moq.MuxCatalogReserved, init: moq.MuxImportVideoInit): moq.MuxImportTrack
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportTrackStreamRef {
	fun demand(): moq.TrackDemand
	fun name(): rust2.std.Str
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportTrackStreamRefMut : MuxImportTrackStreamRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
}
class BorrowedMuxImportTrackStream internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportTrackStreamMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportTrackStream internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportTrackStreamRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun initialize(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxImportTrackFinished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun videoExtra(request: moq.TrackRequest, reserved: moq.MuxCatalogReservedExtra, init: moq.MuxImportVideoInit): moq.MuxImportTrackStream
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun videoExt(request: moq.TrackRequest, reserved: moq.MuxCatalogReservedExt, init: moq.MuxImportVideoInit): moq.MuxImportTrackStream
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun videoUnit(request: moq.TrackRequest, reserved: moq.MuxCatalogReserved, init: moq.MuxImportVideoInit): moq.MuxImportTrackStream
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxJsonSnapshotJsonRef {
	fun name(): BorrowedStr
	fun consume(): moq.TrackSubscriber
	fun demand(): moq.TrackDemand
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun refresh()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxJsonSnapshotJsonRefMut : MuxJsonSnapshotJsonRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun update(value: moq.JsonRef, timestamp: moq.Timestamp)
}
class BorrowedMuxJsonSnapshotJson internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxJsonSnapshotJsonMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxJsonSnapshotJson internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxJsonSnapshotJsonRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish()
	@kotlin.jvm.Throws(MuxErrorException::class) fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxJsonStreamJsonRef {
	fun name(): BorrowedStr
	fun consume(): moq.TrackSubscriber
	fun demand(): moq.TrackDemand
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxJsonStreamJsonRefMut : MuxJsonStreamJsonRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun append(value: moq.JsonRef, timestamp: moq.Timestamp)
}
class BorrowedMuxJsonStreamJson internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxJsonStreamJsonMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxJsonStreamJson internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxJsonStreamJsonRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish()
	@kotlin.jvm.Throws(MuxErrorException::class) fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxJsonConsumerJsonRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxJsonConsumerJsonRefMut : MuxJsonConsumerJsonRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedJson?
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun latest(): moq.MoqJsonTimedJson?
}
class BorrowedMuxJsonConsumerJson internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxJsonConsumerJsonMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxJsonConsumerJson internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxJsonConsumerJsonRefMut {
	override fun close()
	fun mode(): moq.HangCatalogMode
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedJson>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) suspend fun fromTrack(track: moq.TrackConsumer, config: moq.HangCatalogJsonConfigRef): moq.MuxJsonConsumerJson
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxJsonConfigRef {
	fun clone(): MuxJsonConfig
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxJsonConfigRefMut : MuxJsonConfigRef {
	fun schemaSet(value: rust2.std.Str?)
}
class BorrowedMuxJsonConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxJsonConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxJsonConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	val schemaGet: rust2.std.Str?
	fun withSchema(schema: rust2.std.Str): moq.MuxJsonConfig
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxJsonConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxJsonOptionsRef {
	fun clone(): MuxJsonOptions
	val deltasGet: kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxJsonOptionsRefMut : MuxJsonOptionsRef {
	fun deltasSet(value: kotlin.Boolean)
}
class BorrowedMuxJsonOptions internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxJsonOptionsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxJsonOptions internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxJsonOptionsRefMut {
	override fun close()
	fun debug(): kotlin.String
	fun withDeltas(deltas: kotlin.Boolean): moq.MuxJsonOptions
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxJsonOptions
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxRateGrantRef {
	fun policy(): moq.BorrowedMuxRatePolicy
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxRateGrantRefMut : MuxRateGrantRef {
	fun assume(target: moq.MuxRateTarget)
	fun setPolicy(policy: moq.MuxRatePolicy)
	@kotlin.jvm.Throws(ErrorException::class) suspend fun next(): moq.MuxRateTarget
	fun failed()
}
class BorrowedMuxRateGrant internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxRateGrantMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxRateGrant internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxRateGrantRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(grant: moq.BandwidthConsumer, policy: moq.MuxRatePolicy): moq.MuxRateGrant
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxRatePolicyRef {
	fun clone(): MuxRatePolicy
	@get:kotlin.jvm.JvmName("getMaxGet-kotlin") val maxGet: moq.BandwidthRate
	@kotlin.jvm.JvmName("getMaxGet") fun `getMaxGet-java`(): moq.BandwidthRate?
	@get:kotlin.jvm.JvmName("getMinGet-kotlin") val minGet: moq.BandwidthRate
	@kotlin.jvm.JvmName("getMinGet") fun `getMinGet-java`(): moq.BandwidthRate?
	@get:kotlin.jvm.JvmName("getLowerGet") val lowerGet: moq.BandwidthRate?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxRatePolicyRefMut : MuxRatePolicyRef {
	@kotlin.jvm.JvmName("maxSet-kotlin") fun maxSet(value: moq.BandwidthRate)
	@kotlin.jvm.JvmName("maxSet") fun `maxSet-java`(_0: moq.BandwidthRate?)
	@kotlin.jvm.JvmName("minSet-kotlin") fun minSet(value: moq.BandwidthRate)
	@kotlin.jvm.JvmName("minSet") fun `minSet-java`(_0: moq.BandwidthRate?)
	@kotlin.jvm.JvmName("lowerSet") fun lowerSet(value: moq.BandwidthRate?)
}
class BorrowedMuxRatePolicy internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxRatePolicyMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxRatePolicy internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxRatePolicyRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") fun new(max: moq.BandwidthRate): moq.MuxRatePolicy
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxRateControlRef {
	fun clone(): MuxRateControl
	fun target(): moq.MuxRateTarget
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxRateControlRefMut : MuxRateControlRef {
	fun setProbed(probed: kotlin.Boolean)
	@kotlin.jvm.JvmName("update-kotlin") fun update(estimate: moq.BandwidthRate?, now: moq.ClockInstant): moq.MuxRateTarget?
	@kotlin.jvm.JvmName("update") fun `update-java`(_0: moq.BandwidthRate?, _1: moq.ClockInstant?): moq.MuxRateTarget?
}
class BorrowedMuxRateControl internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxRateControlMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxRateControl internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxRateControlRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(policy: moq.MuxRatePolicy): moq.MuxRateControl
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSelectBroadcastRef {
	fun clone(): MuxSelectBroadcast
	fun hasVideo(): kotlin.Boolean
	fun hasAudio(): kotlin.Boolean
	fun retainExtra(catalog: moq.HangCatalog_ExtraRefMut)
	fun retainExt(catalog: moq.HangCatalogExtRefMut)
	fun retainUnit(catalog: moq.HangCatalogRefMut)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSelectBroadcastRefMut : MuxSelectBroadcastRef {}
class BorrowedMuxSelectBroadcast internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxSelectBroadcastMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxSelectBroadcast internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxSelectBroadcastRefMut {
	override fun close()
	fun debug(): kotlin.String
	fun video(video: moq.MuxSelectVideo): moq.MuxSelectBroadcast
	fun audio(audio: moq.MuxSelectAudio): moq.MuxSelectBroadcast
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxSelectBroadcast
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSelectVideoRef {
	fun clone(): MuxSelectVideo
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSelectVideoRefMut : MuxSelectVideoRef {}
class BorrowedMuxSelectVideo internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxSelectVideoMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxSelectVideo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxSelectVideoRefMut {
	override fun close()
	fun debug(): kotlin.String
	fun name(name: rust2.std.Str): moq.MuxSelectVideo
	fun codec(codec: moq.HangCatalogVideoCodecKind): moq.MuxSelectVideo
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxSelectVideo
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSelectAudioRef {
	fun clone(): MuxSelectAudio
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSelectAudioRefMut : MuxSelectAudioRef {}
class BorrowedMuxSelectAudio internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxSelectAudioMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxSelectAudio internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxSelectAudioRefMut {
	override fun close()
	fun debug(): kotlin.String
	fun name(name: rust2.std.Str): moq.MuxSelectAudio
	fun codec(codec: moq.HangCatalogAudioCodecKind): moq.MuxSelectAudio
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxSelectAudio
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSyncTrackRef {
	@kotlin.jvm.JvmName("received-kotlin") fun received(timestamp: moq.Timestamp, now: moq.ClockInstant): kotlin.Boolean
	@kotlin.jvm.JvmName("received") fun `received-java`(_0: moq.Timestamp, _1: moq.ClockInstant?): kotlin.Boolean
	fun reset()
	fun setTarget(target: rust2.std.Duration): kotlin.Boolean
	suspend fun delayChanged(seen: rust2.std.Duration): rust2.std.Duration
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSyncTrackRefMut : MuxSyncTrackRef {}
class BorrowedMuxSyncTrack internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxSyncTrackMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxSyncTrack internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxSyncTrackRefMut {
	override fun close()
}
class MuxSyncSchedule internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxSyncSchedule
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun delay(): rust2.std.Duration
	@kotlin.jvm.JvmName("due") fun due(timestamp: moq.Timestamp): moq.ClockInstant?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSyncProducerRef {
	fun clone(): MuxSyncProducer
	fun consume(): moq.MuxSyncConsumer
	fun track(kind: moq.MuxContainerKind): moq.MuxSyncTrack
	@kotlin.jvm.JvmName("due") fun due(timestamp: moq.Timestamp): moq.ClockInstant?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSyncProducerRefMut : MuxSyncProducerRef {}
class BorrowedMuxSyncProducer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxSyncProducerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxSyncProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxSyncProducerRefMut {
	override fun close()
	fun reset(delay: rust2.std.Duration): moq.MuxSyncProducer
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(delay: rust2.std.Duration): moq.MuxSyncProducer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSyncConsumerRef {
	fun clone(): MuxSyncConsumer
	fun delay(): rust2.std.Duration
	@kotlin.jvm.JvmName("due") fun due(timestamp: moq.Timestamp): moq.ClockInstant?
	@kotlin.jvm.JvmName("position-kotlin") fun position(at: moq.ClockInstant): rust2.std.Duration?
	@kotlin.jvm.JvmName("position") fun `position-java`(_0: moq.ClockInstant?): rust2.std.Duration?
	fun schedule(): moq.MuxSyncSchedule
	suspend fun changed(seen: moq.MuxSyncSchedule): moq.MuxSyncSchedule
	@kotlin.jvm.JvmName("present-kotlin") fun present(timestamps: kotlin.collections.List<moq.Timestamp>, now: moq.ClockInstant): rust2.std.USize?
	@kotlin.jvm.JvmName("present") fun `present-java`(_0: kotlin.collections.List<moq.Timestamp>, _1: moq.ClockInstant?): rust2.std.USize?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxSyncConsumerRefMut : MuxSyncConsumerRef {}
class BorrowedMuxSyncConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxSyncConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxSyncConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxSyncConsumerRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsErrorRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsErrorRefMut : TokioTlsErrorRef {}
class BorrowedTokioTlsError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioTlsErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioTlsError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioTlsErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsIdentityRef {
	fun clone(): TokioTlsIdentity
	fun fingerprint(): BorrowedStr
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsIdentityRefMut : TokioTlsIdentityRef {}
class BorrowedTokioTlsIdentity internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioTlsIdentityMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioTlsIdentity internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioTlsIdentityRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(TokioTlsErrorException::class) fun generate(hostnames: kotlin.collections.List<rust2.std.Str>): moq.TokioTlsIdentity
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsConnectRef {
	fun clone(): TokioTlsConnect
	val systemRootsGet: kotlin.Boolean?
	val insecureGet: kotlin.Boolean?
	fun deprecated(): moq.MoqTokioCliDeprecated
	@kotlin.jvm.Throws(TokioTlsErrorException::class) fun build(): moq.RustlsClientConfig
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsConnectRefMut : TokioTlsConnectRef {
	fun rootSet(value: kotlin.collections.List<rust2.std.PathBuf>)
	fun systemRootsSet(value: kotlin.Boolean?)
	fun fingerprintSet(value: kotlin.collections.List<rust2.std.Str>)
	fun identitySet(value: moq.TokioTlsIdentity?)
	fun certSet(value: rust2.std.PathBuf?)
	fun keySet(value: rust2.std.PathBuf?)
	fun insecureSet(value: kotlin.Boolean?)
	fun hostNameSet(value: rust2.std.Str?)
}
class BorrowedTokioTlsConnect internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioTlsConnectMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioTlsConnect internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioTlsConnectRefMut {
	override fun close()
	fun debug(): kotlin.String
	val rootGet: kotlin.collections.List<rust2.std.PathBuf>
	val fingerprintGet: kotlin.collections.List<rust2.std.Str>
	val identityGet: moq.TokioTlsIdentity?
	val certGet: rust2.std.PathBuf?
	val keyGet: rust2.std.PathBuf?
	val hostNameGet: rust2.std.Str?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioTlsConnect
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsListenRef {
	fun clone(): TokioTlsListen
	val requireGet: kotlin.Boolean
	@kotlin.jvm.Throws(TokioTlsErrorException::class) fun load(): moq.TokioTlsServe
	fun deprecated(): moq.MoqTokioCliDeprecated
	@kotlin.jvm.Throws(TokioTlsErrorException::class) fun loadRoots(): moq.RustlsRootCertStore
	@kotlin.jvm.Throws(TokioTlsErrorException::class) fun serverConfig(alpn: kotlin.collections.List<rust2.std.Bytes>): moq.RustlsServerConfig
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsListenRefMut : TokioTlsListenRef {
	fun certSet(value: kotlin.collections.List<rust2.std.PathBuf>)
	fun keySet(value: kotlin.collections.List<rust2.std.PathBuf>)
	fun generateSet(value: kotlin.collections.List<rust2.std.Str>)
	fun identitySet(value: moq.TokioTlsIdentity?)
	fun requireSet(value: kotlin.Boolean)
	fun rootSet(value: kotlin.collections.List<rust2.std.PathBuf>)
}
class BorrowedTokioTlsListen internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioTlsListenMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioTlsListen internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioTlsListenRefMut {
	override fun close()
	fun debug(): kotlin.String
	val certGet: kotlin.collections.List<rust2.std.PathBuf>
	val keyGet: kotlin.collections.List<rust2.std.PathBuf>
	val generateGet: kotlin.collections.List<rust2.std.Str>
	val identityGet: moq.TokioTlsIdentity?
	val rootGet: kotlin.collections.List<rust2.std.PathBuf>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioTlsListen
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsServeRef {
	fun clone(): TokioTlsServe
	fun certificates(): moq.TokioTlsCertificates
	@kotlin.jvm.Throws(TokioTlsErrorException::class) fun config(alpn: kotlin.collections.List<rust2.std.Bytes>): moq.RustlsServerConfig
	fun peer(chain: kotlin.collections.List<moq.RustlsPkiTypesCertificateDer>): moq.TokioTlsPeerIdentity
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsServeRefMut : TokioTlsServeRef {}
class BorrowedTokioTlsServe internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioTlsServeMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioTlsServe internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioTlsServeRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsPeerIdentityRef {
	fun clone(): TokioTlsPeerIdentity
	fun fingerprint(): rust2.std.Str?
	fun name(): rust2.std.Str?
	@kotlin.jvm.Throws(TokioTlsErrorException::class) fun lineage(): kotlin.collections.List<rust2.std.Str>
	fun issuer(): rust2.std.Str?
	@kotlin.jvm.JvmName("expiry") fun expiry(): moq.ClockWall?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsPeerIdentityRefMut : TokioTlsPeerIdentityRef {}
class BorrowedTokioTlsPeerIdentity internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioTlsPeerIdentityMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioTlsPeerIdentity internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioTlsPeerIdentityRefMut {
	override fun close()
	fun debug(): kotlin.String
	fun chain(): kotlin.collections.List<moq.RustlsPkiTypesCertificateDer>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsCertificatesRef {
	fun clone(): TokioTlsCertificates
	fun fingerprints(): kotlin.collections.List<rust2.std.Str>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsCertificatesRefMut : TokioTlsCertificatesRef {}
class BorrowedTokioTlsCertificates internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioTlsCertificatesMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioTlsCertificates internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioTlsCertificatesRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(TokioTlsErrorException::class) fun fromPem(chain: rust2.std.Bytes): moq.TokioTlsCertificates
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsKeyLogRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioTlsKeyLogRefMut : TokioTlsKeyLogRef {}
class BorrowedTokioTlsKeyLog internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioTlsKeyLogMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioTlsKeyLog internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioTlsKeyLogRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(TokioTlsErrorException::class) fun open(path: rust2.std.PathBuf): moq.TokioTlsKeyLog
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioClientConfigRef {
	fun clone(): TokioClientConfig
	val connectGet: moq.BorrowedTokioConnectConfig
	val quicGet: moq.BorrowedTokioQuicConfig
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioClientConfigRefMut : TokioClientConfigRef {
	fun connectSet(value: moq.TokioConnectConfig)
	fun quicSet(value: moq.TokioQuicConfig)
}
class BorrowedTokioClientConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioClientConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioClientConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioClientConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	@kotlin.jvm.Throws(TokioErrorException::class) fun init(): moq.TokioClient
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioClientConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioConnectConfigRef {
	fun clone(): TokioConnectConfig
	val bindGet: rust2.std.SocketAddr?
	val raceGet: moq.TokioDuration?
	val resolutionDelayGet: moq.TokioDuration?
	val timeoutGet: moq.MoqTokioCliBound?
	val tlsGet: moq.BorrowedTokioTlsConnect
	val backoffGet: moq.BorrowedTokioBackoff
	val goawayGet: moq.BorrowedMoqTokioConnectionHandover
	val websocketGet: moq.BorrowedMoqTokioWebsocketConfig
	fun deprecated(): moq.MoqTokioCliDeprecated
	fun versions(): moq.Versions
	fun resolve(): moq.MoqTokioConnectResolved
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioConnectConfigRefMut : TokioConnectConfigRef {
	fun urlSet(value: moq.Url?)
	fun tokensSet(value: kotlin.collections.List<moq.AuthToken>)
	fun bindSet(value: rust2.std.SocketAddr?)
	fun raceSet(value: moq.TokioDuration?)
	fun resolutionDelaySet(value: moq.TokioDuration?)
	fun timeoutSet(value: moq.MoqTokioCliBound?)
	fun versionSet(value: kotlin.collections.List<moq.Version>)
	fun implementationSet(value: rust2.std.Str?)
	fun tlsSet(value: moq.TokioTlsConnect)
	fun backoffSet(value: moq.TokioBackoff)
	fun goawaySet(value: moq.MoqTokioConnectionHandover)
	fun websocketSet(value: moq.MoqTokioWebsocketConfig)
}
class BorrowedTokioConnectConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioConnectConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioConnectConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioConnectConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	val urlGet: moq.Url?
	val tokensGet: kotlin.collections.List<moq.AuthToken>
	val versionGet: kotlin.collections.List<moq.Version>
	val implementationGet: rust2.std.Str?
	@kotlin.jvm.Throws(TokioErrorException::class) fun init(quic: moq.TokioQuicConfig): moq.TokioClient
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioConnectConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioConnectionMonitorRef {
	fun clone(): TokioConnectionMonitor
	fun state(): moq.MoqTokioConnectionObservation
	@kotlin.jvm.JvmName("stateChanged") @kotlin.jvm.Throws(TokioErrorException::class) suspend fun stateChanged(after: kotlin.ULong): moq.MoqTokioConnectionObservation
	fun presence(): moq.StatsPresence
	fun stats(): moq.SessionStats?
	fun failure(): moq.TokioError?
	fun snapshot(): moq.MoqTokioConnectionSnapshot?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioConnectionMonitorRefMut : TokioConnectionMonitorRef {
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun pollPresence(): moq.StatsPresence
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun presenceChanged(): moq.StatsPresence
}
class BorrowedTokioConnectionMonitor internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioConnectionMonitorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioConnectionMonitor internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioConnectionMonitorRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioListenConfigRef {
	fun clone(): TokioListenConfig
	val tcpGet: moq.BorrowedMoqTokioTcpConfig
	val unixGet: moq.BorrowedMoqTokioUnixConfig
	val timeoutGet: moq.MoqTokioCliBound?
	val tlsGet: moq.BorrowedTokioTlsListen
	@get:kotlin.jvm.JvmName("getPreferredV4Get") val preferredV4Get: rust2.std.SocketAddrV4?
	val preferredV6Get: rust2.std.SocketAddrV6?
	val lbGet: moq.BorrowedMoqTokioListenLoadBalancer
	val resetGet: moq.BorrowedMoqTokioListenReset
	fun deprecated(): moq.MoqTokioCliDeprecated
	@kotlin.jvm.Throws(TokioErrorException::class) fun resolvedTimeout(): rust2.std.Duration?
	@kotlin.jvm.Throws(TokioErrorException::class) fun resolve(): moq.MoqTokioListenResolved
	fun versions(): moq.Versions
	@kotlin.jvm.Throws(TokioErrorException::class) fun server(): moq.Server
	fun hasExplicitBind(): kotlin.Boolean
	fun servesQuic(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioListenConfigRefMut : TokioListenConfigRef {
	fun bindSet(value: moq.TokioListenBind?)
	fun tcpSet(value: moq.MoqTokioTcpConfig)
	fun unixSet(value: moq.MoqTokioUnixConfig)
	fun versionSet(value: kotlin.collections.List<moq.Version>)
	fun implementationSet(value: rust2.std.Str?)
	fun timeoutSet(value: moq.MoqTokioCliBound?)
	fun tlsSet(value: moq.TokioTlsListen)
	@kotlin.jvm.JvmName("preferredV4Set") fun preferredV4Set(value: rust2.std.SocketAddrV4?)
	fun preferredV6Set(value: rust2.std.SocketAddrV6?)
	fun lbSet(value: moq.MoqTokioListenLoadBalancer)
	fun resetSet(value: moq.MoqTokioListenReset)
}
class BorrowedTokioListenConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioListenConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioListenConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioListenConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	val bindGet: moq.TokioListenBind?
	val versionGet: kotlin.collections.List<moq.Version>
	val implementationGet: rust2.std.Str?
	@kotlin.jvm.Throws(TokioErrorException::class) fun init(quic: moq.TokioQuicConfig): moq.TokioServer
	@kotlin.jvm.Throws(TokioErrorException::class) fun initStreams(): moq.TokioServer
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioListenConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioQuicConfigRef {
	fun clone(): TokioQuicConfig
	@get:kotlin.jvm.JvmName("getMaxStreamsGet") val maxStreamsGet: kotlin.ULong?
	val gsoGet: kotlin.Boolean?
	val idleTimeoutGet: moq.MoqTokioCliBound?
	val pingIntervalGet: moq.TokioDuration?
	val mtuDiscoveryGet: kotlin.Boolean?
	val congestionControlGet: moq.MoqTokioQuicCongestionControl?
	@get:kotlin.jvm.JvmName("getReceiveWindowGet") val receiveWindowGet: kotlin.ULong?
	@get:kotlin.jvm.JvmName("getStreamReceiveWindowGet") val streamReceiveWindowGet: kotlin.ULong?
	@get:kotlin.jvm.JvmName("getSendWindowGet") val sendWindowGet: kotlin.ULong?
	fun deprecated(): moq.MoqTokioCliDeprecated
	@kotlin.jvm.Throws(TokioErrorException::class) fun validate()
	fun resolve(): moq.MoqTokioQuicResolved
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioQuicConfigRefMut : TokioQuicConfigRef {
	@kotlin.jvm.JvmName("maxStreamsSet") fun maxStreamsSet(value: kotlin.ULong?)
	fun gsoSet(value: kotlin.Boolean?)
	fun idleTimeoutSet(value: moq.MoqTokioCliBound?)
	fun pingIntervalSet(value: moq.TokioDuration?)
	fun mtuDiscoverySet(value: kotlin.Boolean?)
	fun congestionControlSet(value: moq.MoqTokioQuicCongestionControl?)
	@kotlin.jvm.JvmName("receiveWindowSet") fun receiveWindowSet(value: kotlin.ULong?)
	@kotlin.jvm.JvmName("streamReceiveWindowSet") fun streamReceiveWindowSet(value: kotlin.ULong?)
	@kotlin.jvm.JvmName("sendWindowSet") fun sendWindowSet(value: kotlin.ULong?)
	fun qlogSet(value: rust2.std.PathBuf?)
	fun keylogSet(value: rust2.std.PathBuf?)
}
class BorrowedTokioQuicConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioQuicConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioQuicConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioQuicConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	val qlogGet: rust2.std.PathBuf?
	val keylogGet: rust2.std.PathBuf?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioQuicConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioServerConfigRef {
	val admissionGet: moq.BorrowedKuicSockAdmissionAdmission
	val listenGet: moq.BorrowedTokioListenConfig
	val quicGet: moq.BorrowedTokioQuicConfig
	val websocketGet: moq.BorrowedMoqTokioWebsocketListener?
	val statsGet: moq.BorrowedStatsSession
	val demuxGet: moq.BorrowedMoqTokioQuicDemuxDemux
	val streamsGet: moq.BorrowedMoqTokioServerStreams
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioServerConfigRefMut : TokioServerConfigRef {
	fun tlsSet(value: moq.TokioTlsServe?)
	fun admissionSet(value: moq.KuicSockAdmissionAdmission)
	fun listenSet(value: moq.TokioListenConfig)
	fun quicSet(value: moq.TokioQuicConfig)
	fun websocketSet(value: moq.MoqTokioWebsocketListener?)
	fun publisherSet(value: moq.OriginConsumer?)
	fun subscriberSet(value: moq.OriginProducer?)
	fun statsSet(value: moq.StatsSession)
	fun demuxSet(value: moq.MoqTokioQuicDemuxDemux)
	fun streamsSet(value: moq.MoqTokioServerStreams)
}
class BorrowedTokioServerConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioServerConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioServerConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioServerConfigRefMut {
	override fun close()
	val tlsGet: moq.TokioTlsServe?
	val publisherGet: moq.OriginConsumer?
	val subscriberGet: moq.OriginProducer?
	@kotlin.jvm.Throws(TokioErrorException::class) fun init(): moq.TokioServer
	@kotlin.jvm.Throws(TokioErrorException::class) fun initStreams(): moq.TokioServer
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioServerConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioServerListenerRef {
	fun localAddr(): rust2.std.SocketAddr?
	fun websocketLocalAddr(): rust2.std.SocketAddr?
	fun tcpLocalAddr(): rust2.std.SocketAddr?
	fun certificates(): moq.TokioTlsCertificates
	fun acceptHealth(): kotlin.collections.List<moq.MoqTokioAcceptHealth>
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioServerListenerRefMut : TokioServerListenerRef {
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun accept(): moq.TokioServerRequest
	suspend fun closeStreams()
}
class BorrowedTokioServerListener internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioServerListenerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioServerListener internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioServerListenerRefMut {
	override fun close()
	suspend fun close_()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioServerRequestRef {
	fun quicLimits(): moq.MoqTokioServerQuicLimits?
	fun transport(): moq.TokioTransport
	fun url(): moq.BorrowedUrl?
	fun authority(): BorrowedStr?
	fun path(): BorrowedStr
	fun query(): BorrowedStr?
	fun remoteAddr(): rust2.std.SocketAddr?
	fun localAddr(): rust2.std.SocketAddr?
	fun serverName(): BorrowedStr?
	fun alpn(): BorrowedStr?
	fun role(): moq.SetupRole?
	fun auth(): moq.AuthHandle
	@kotlin.jvm.JvmName("peerNode") fun peerNode(): rust2.std.NonZeroU64?
	fun peerImplementation(): BorrowedStr?
	fun peerIdentity(): moq.TokioTlsPeerIdentity?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TokioServerRequestRefMut : TokioServerRequestRef {
	suspend fun expired()
	fun requests(): moq.AuthRequests
}
class BorrowedTokioServerRequest internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTokioServerRequestMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TokioServerRequest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TokioServerRequestRefMut {
	override fun close()
	fun reject(code: moq.SessionError)
	fun withPublisherProducer(publish: moq.OriginProducerRef): moq.TokioServerRequest
	fun withPublisherConsumer(publish: moq.OriginConsumerRef): moq.TokioServerRequest
	fun withSubscriber(subscribe: moq.OriginProducer): moq.TokioServerRequest
	@kotlin.jvm.JvmName("withPeerNode-kotlin") fun withPeerNode(node: rust2.std.NonZeroU64): moq.TokioServerRequest
	fun withStats(stats: moq.StatsSession): moq.TokioServerRequest
	fun withLimits(limits: moq.SessionLimits): moq.TokioServerRequest
	@kotlin.jvm.Throws(StringException::class) fun withQuicLimits(limits: moq.KuicLimits): moq.TokioServerRequest
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun ok(): moq.Session
	fun token(): moq.SetupToken?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TransportMemoryConfigRef {
	fun clone(): TransportMemoryConfig
	@get:kotlin.jvm.JvmName("getStreamBufferGet-kotlin") val streamBufferGet: rust2.std.USize
	@kotlin.jvm.JvmName("getStreamBufferGet") fun `getStreamBufferGet-java`(): rust2.std.USize?
	@get:kotlin.jvm.JvmName("getMaxConcurrentUniStreamsGet") val maxConcurrentUniStreamsGet: rust2.std.USize?
	@get:kotlin.jvm.JvmName("getMaxConcurrentBiStreamsGet") val maxConcurrentBiStreamsGet: rust2.std.USize?
	val latencyGet: rust2.std.Duration
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TransportMemoryConfigRefMut : TransportMemoryConfigRef {
	@kotlin.jvm.JvmName("streamBufferSet-kotlin") fun streamBufferSet(value: rust2.std.USize)
	@kotlin.jvm.JvmName("streamBufferSet") fun `streamBufferSet-java`(_0: rust2.std.USize?)
	fun protocolSet(value: rust2.std.Str?)
	@kotlin.jvm.JvmName("maxConcurrentUniStreamsSet") fun maxConcurrentUniStreamsSet(value: rust2.std.USize?)
	@kotlin.jvm.JvmName("maxConcurrentBiStreamsSet") fun maxConcurrentBiStreamsSet(value: rust2.std.USize?)
	fun latencySet(value: rust2.std.Duration)
}
class BorrowedTransportMemoryConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTransportMemoryConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TransportMemoryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TransportMemoryConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	val protocolGet: rust2.std.Str?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TransportMemoryConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TransportMemorySessionRef {
	fun clone(): TransportMemorySession
	fun closer(): moq.TransportMemoryCloser
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TransportMemorySessionRefMut : TransportMemorySessionRef {}
class BorrowedTransportMemorySession internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTransportMemorySessionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TransportMemorySession internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TransportMemorySessionRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TransportMemoryCloserRef {
	fun clone(): TransportMemoryCloser
	fun isClosed(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface TransportMemoryCloserRefMut : TransportMemoryCloserRef {}
class BorrowedTransportMemoryCloser internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedTransportMemoryCloserMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class TransportMemoryCloser internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, TransportMemoryCloserRefMut {
	override fun close()
	@kotlin.jvm.JvmName("close_") fun close_(code: kotlin.UInt, reason: rust2.std.Str)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogHangConsumerRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogHangConsumerRefMut : MuxCatalogHangConsumerRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedCatalog?
}
class BorrowedMuxCatalogHangConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogHangConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogHangConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogHangConsumerRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedCatalog>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackConsumer): moq.MuxCatalogHangConsumer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogHangConsumerExtraRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogHangConsumerExtraRefMut : MuxCatalogHangConsumerExtraRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedCatalogExtra?
}
class BorrowedMuxCatalogHangConsumerExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogHangConsumerExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogHangConsumerExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogHangConsumerExtraRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedCatalogExtra>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackConsumer): moq.MuxCatalogHangConsumerExtra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogHangConsumerExtRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogHangConsumerExtRefMut : MuxCatalogHangConsumerExtRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedCatalogExt?
}
class BorrowedMuxCatalogHangConsumerExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogHangConsumerExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogHangConsumerExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogHangConsumerExtRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedCatalogExt>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackConsumer): moq.MuxCatalogHangConsumerExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogHangWireRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogHangWireRefMut : MuxCatalogHangWireRef {}
class BorrowedMuxCatalogHangWire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogHangWireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogHangWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogHangWireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic fun legacy(kind: moq.MuxContainerKind): moq.MuxCatalogHangWire
		@kotlin.jvm.JvmStatic fun cmaf(wire: moq.MuxContainerFmp4Wire): moq.MuxCatalogHangWire
		@kotlin.jvm.JvmStatic fun loc(kind: moq.MuxContainerKind): moq.MuxCatalogHangWire
		@kotlin.jvm.JvmStatic fun raw(kind: moq.MuxContainerKind): moq.MuxCatalogHangWire
		@kotlin.jvm.JvmStatic fun cts(kind: moq.MuxContainerKind): moq.MuxCatalogHangWire
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(container: moq.HangCatalogContainerRef, kind: moq.MuxContainerKind): moq.MuxCatalogHangWire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogMsfConsumerRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogMsfConsumerRefMut : MuxCatalogMsfConsumerRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedCatalog?
}
class BorrowedMuxCatalogMsfConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogMsfConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogMsfConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogMsfConsumerRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedCatalog>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber): moq.MuxCatalogMsfConsumer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogMsfConsumerExtraRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogMsfConsumerExtraRefMut : MuxCatalogMsfConsumerExtraRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedCatalogExtra?
}
class BorrowedMuxCatalogMsfConsumerExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogMsfConsumerExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogMsfConsumerExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogMsfConsumerExtraRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedCatalogExtra>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber): moq.MuxCatalogMsfConsumerExtra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogMsfConsumerExtRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCatalogMsfConsumerExtRefMut : MuxCatalogMsfConsumerExtRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedCatalogExt?
}
class BorrowedMuxCatalogMsfConsumerExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCatalogMsfConsumerExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCatalogMsfConsumerExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCatalogMsfConsumerExtRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedCatalogExt>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber): moq.MuxCatalogMsfConsumerExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecAacConfigRef {
	@get:kotlin.jvm.JvmName("getProfileGet") val profileGet: kotlin.UByte
	@get:kotlin.jvm.JvmName("getSampleRateGet") val sampleRateGet: kotlin.UInt
	@get:kotlin.jvm.JvmName("getChannelCountGet") val channelCountGet: kotlin.UInt
	@kotlin.jvm.Throws(MuxCodecAacErrorException::class) fun encode(): rust2.std.Bytes
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecAacConfigRefMut : MuxCodecAacConfigRef {
	@kotlin.jvm.JvmName("profileSet") fun profileSet(value: kotlin.UByte)
	@kotlin.jvm.JvmName("sampleRateSet") fun sampleRateSet(value: kotlin.UInt)
	@kotlin.jvm.JvmName("channelCountSet") fun channelCountSet(value: kotlin.UInt)
}
class BorrowedMuxCodecAacConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecAacConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecAacConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecAacConfigRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(profile: kotlin.UByte, sampleRate: kotlin.UInt, channelCount: kotlin.UInt): moq.MuxCodecAacConfig
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxCodecAacErrorException::class) fun parse(buf: rust2.std.Mut<rust2.std.Bytes>): moq.MuxCodecAacConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecAacErrorRef {
	fun clone(): MuxCodecAacError
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecAacErrorRefMut : MuxCodecAacErrorRef {}
class BorrowedMuxCodecAacError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<MuxCodecAacError>(ptr, len, node, epoch), MuxCodecAacErrorRef {
	override fun toString(): kotlin.String
}
class BorrowedMuxCodecAacErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<MuxCodecAacError>(ptr, len, node, epoch), MuxCodecAacErrorRefMut {
	override fun toString(): kotlin.String
}
class MuxCodecAacError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecAacErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecAacImportRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecAacImportRefMut : MuxCodecAacImportRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxCodecAacImport internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecAacImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecAacImport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecAacImportRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireAudioConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, config: moq.HangCatalogAudioConfig): moq.MuxCodecAacImport
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, config: moq.HangCatalogAudioConfig): moq.MuxCodecAacImport
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, config: moq.HangCatalogAudioConfig): moq.MuxCodecAacImport
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecAnnexbErrorRef {
	fun clone(): MuxCodecAnnexbError
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecAnnexbErrorRefMut : MuxCodecAnnexbErrorRef {}
class BorrowedMuxCodecAnnexbError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<MuxCodecAnnexbError>(ptr, len, node, epoch), MuxCodecAnnexbErrorRef {
	override fun toString(): kotlin.String
}
class BorrowedMuxCodecAnnexbErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<MuxCodecAnnexbError>(ptr, len, node, epoch), MuxCodecAnnexbErrorRefMut {
	override fun toString(): kotlin.String
}
class MuxCodecAnnexbError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecAnnexbErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecAv1ImportRef {
	fun demand(): moq.TrackDemand
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecAv1ImportRefMut : MuxCodecAv1ImportRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frames: kotlin.collections.List<moq.MuxContainerFrame>)
}
class BorrowedMuxCodecAv1Import internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecAv1ImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecAv1Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecAv1ImportRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun initialize(buf: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireVideoConfig
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, hint: moq.MuxCatalogVideoHint): moq.MuxCodecAv1Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, hint: moq.MuxCatalogVideoHint): moq.MuxCodecAv1Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, hint: moq.MuxCatalogVideoHint): moq.MuxCodecAv1Import
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecAv1SplitRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecAv1SplitRefMut : MuxCodecAv1SplitRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun flush(pts: moq.Timestamp?): kotlin.collections.List<moq.MuxContainerFrame>
	fun reset()
}
class BorrowedMuxCodecAv1Split internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecAv1SplitMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecAv1Split internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecAv1SplitRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes, pts: moq.Timestamp?): kotlin.collections.List<moq.MuxContainerFrame>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCodecAv1Split
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.MuxCodecAv1Split
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecFlacImportRef {
	fun demand(): moq.TrackDemand
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecFlacImportRefMut : MuxCodecFlacImportRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxCodecFlacImport internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecFlacImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecFlacImport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecFlacImportRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireAudioConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, config: moq.HangCatalogAudioConfig): moq.MuxCodecFlacImport
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, config: moq.HangCatalogAudioConfig): moq.MuxCodecFlacImport
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, config: moq.HangCatalogAudioConfig): moq.MuxCodecFlacImport
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH264Avc1Ref {
	fun avcc(): BorrowedBytes?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH264Avc1RefMut : MuxCodecH264Avc1Ref {
	@kotlin.jvm.Throws(MuxCodecH264ErrorException::class) fun transform(payload: rust2.std.Bytes): rust2.std.Bytes?
}
class BorrowedMuxCodecH264Avc1 internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecH264Avc1Mut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecH264Avc1 internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecH264Avc1RefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCodecH264Avc1
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.MuxCodecH264Avc1
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH264ErrorRef {
	fun clone(): MuxCodecH264Error
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH264ErrorRefMut : MuxCodecH264ErrorRef {}
class BorrowedMuxCodecH264Error internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<MuxCodecH264Error>(ptr, len, node, epoch), MuxCodecH264ErrorRef {
	override fun toString(): kotlin.String
}
class BorrowedMuxCodecH264ErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<MuxCodecH264Error>(ptr, len, node, epoch), MuxCodecH264ErrorRefMut {
	override fun toString(): kotlin.String
}
class MuxCodecH264Error internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecH264ErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH264AvccRef {
	fun clone(): MuxCodecH264Avcc
	@get:kotlin.jvm.JvmName("getProfileGet") val profileGet: kotlin.UByte
	@get:kotlin.jvm.JvmName("getConstraintsGet") val constraintsGet: kotlin.UByte
	@get:kotlin.jvm.JvmName("getLevelGet") val levelGet: kotlin.UByte
	@get:kotlin.jvm.JvmName("getLengthSizeGet-kotlin") val lengthSizeGet: rust2.std.USize
	@kotlin.jvm.JvmName("getLengthSizeGet") fun `getLengthSizeGet-java`(): rust2.std.USize?
	@get:kotlin.jvm.JvmName("getCodedWidthGet") val codedWidthGet: kotlin.UInt?
	@get:kotlin.jvm.JvmName("getCodedHeightGet") val codedHeightGet: kotlin.UInt?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH264AvccRefMut : MuxCodecH264AvccRef {
	@kotlin.jvm.JvmName("profileSet") fun profileSet(value: kotlin.UByte)
	@kotlin.jvm.JvmName("constraintsSet") fun constraintsSet(value: kotlin.UByte)
	@kotlin.jvm.JvmName("levelSet") fun levelSet(value: kotlin.UByte)
	@kotlin.jvm.JvmName("lengthSizeSet-kotlin") fun lengthSizeSet(value: rust2.std.USize)
	@kotlin.jvm.JvmName("lengthSizeSet") fun `lengthSizeSet-java`(_0: rust2.std.USize?)
	fun spsSet(value: kotlin.collections.List<rust2.std.Bytes>)
	fun ppsSet(value: kotlin.collections.List<rust2.std.Bytes>)
	@kotlin.jvm.JvmName("codedWidthSet") fun codedWidthSet(value: kotlin.UInt?)
	@kotlin.jvm.JvmName("codedHeightSet") fun codedHeightSet(value: kotlin.UInt?)
}
class BorrowedMuxCodecH264Avcc internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecH264AvccMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecH264Avcc internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecH264AvccRefMut {
	override fun close()
	fun debug(): kotlin.String
	val spsGet: kotlin.collections.List<rust2.std.Bytes>
	val ppsGet: kotlin.collections.List<rust2.std.Bytes>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxCodecH264ErrorException::class) fun parse(avcc: rust2.std.Bytes): moq.MuxCodecH264Avcc
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH264ImportRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun track(): moq.BorrowedTrackProducer
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH264ImportRefMut : MuxCodecH264ImportRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
	@kotlin.jvm.Throws(MuxErrorException::class) fun observeReorder(reorder: rust2.std.Duration)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frames: kotlin.collections.List<moq.MuxContainerFrame>)
}
class BorrowedMuxCodecH264Import internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecH264ImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecH264Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecH264ImportRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun initialize(buf: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireVideoConfig
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, hint: moq.MuxCatalogVideoHint): moq.MuxCodecH264Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, hint: moq.MuxCatalogVideoHint): moq.MuxCodecH264Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, hint: moq.MuxCatalogVideoHint): moq.MuxCodecH264Import
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH264SplitRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH264SplitRefMut : MuxCodecH264SplitRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun flush(pts: moq.Timestamp?): kotlin.collections.List<moq.MuxContainerFrame>
	fun reset()
}
class BorrowedMuxCodecH264Split internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecH264SplitMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecH264Split internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecH264SplitRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes, pts: moq.Timestamp?): kotlin.collections.List<moq.MuxContainerFrame>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCodecH264Split
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.MuxCodecH264Split
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH265Hvc1Ref {
	fun hvcc(): BorrowedBytes?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH265Hvc1RefMut : MuxCodecH265Hvc1Ref {
	@kotlin.jvm.Throws(MuxCodecH265ErrorException::class) fun transform(payload: rust2.std.Bytes): rust2.std.Bytes?
}
class BorrowedMuxCodecH265Hvc1 internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecH265Hvc1Mut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecH265Hvc1 internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecH265Hvc1RefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCodecH265Hvc1
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.MuxCodecH265Hvc1
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH265ErrorRef {
	fun clone(): MuxCodecH265Error
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH265ErrorRefMut : MuxCodecH265ErrorRef {}
class BorrowedMuxCodecH265Error internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<MuxCodecH265Error>(ptr, len, node, epoch), MuxCodecH265ErrorRef {
	override fun toString(): kotlin.String
}
class BorrowedMuxCodecH265ErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<MuxCodecH265Error>(ptr, len, node, epoch), MuxCodecH265ErrorRefMut {
	override fun toString(): kotlin.String
}
class MuxCodecH265Error internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecH265ErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH265HvccRef {
	fun clone(): MuxCodecH265Hvcc
	@get:kotlin.jvm.JvmName("getLengthSizeGet-kotlin") val lengthSizeGet: rust2.std.USize
	@kotlin.jvm.JvmName("getLengthSizeGet") fun `getLengthSizeGet-java`(): rust2.std.USize?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH265HvccRefMut : MuxCodecH265HvccRef {
	@kotlin.jvm.JvmName("lengthSizeSet-kotlin") fun lengthSizeSet(value: rust2.std.USize)
	@kotlin.jvm.JvmName("lengthSizeSet") fun `lengthSizeSet-java`(_0: rust2.std.USize?)
	fun vpsSet(value: kotlin.collections.List<rust2.std.Bytes>)
	fun spsSet(value: kotlin.collections.List<rust2.std.Bytes>)
	fun ppsSet(value: kotlin.collections.List<rust2.std.Bytes>)
}
class BorrowedMuxCodecH265Hvcc internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecH265HvccMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecH265Hvcc internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecH265HvccRefMut {
	override fun close()
	fun debug(): kotlin.String
	val vpsGet: kotlin.collections.List<rust2.std.Bytes>
	val spsGet: kotlin.collections.List<rust2.std.Bytes>
	val ppsGet: kotlin.collections.List<rust2.std.Bytes>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxCodecH265ErrorException::class) fun parse(hvcc: rust2.std.Bytes): moq.MuxCodecH265Hvcc
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH265ImportRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
	fun track(): moq.BorrowedTrackProducer
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.JvmName("reportBitrate") fun `reportBitrate-java`(_0: moq.BandwidthRate?)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH265ImportRefMut : MuxCodecH265ImportRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
	@kotlin.jvm.Throws(MuxErrorException::class) fun observeReorder(reorder: rust2.std.Duration)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frames: kotlin.collections.List<moq.MuxContainerFrame>)
}
class BorrowedMuxCodecH265Import internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecH265ImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecH265Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecH265ImportRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun initialize(buf: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireVideoConfig
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, hint: moq.MuxCatalogVideoHint): moq.MuxCodecH265Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, hint: moq.MuxCatalogVideoHint): moq.MuxCodecH265Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, hint: moq.MuxCatalogVideoHint): moq.MuxCodecH265Import
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH265SplitRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecH265SplitRefMut : MuxCodecH265SplitRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun flush(pts: moq.Timestamp?): kotlin.collections.List<moq.MuxContainerFrame>
	fun reset()
}
class BorrowedMuxCodecH265Split internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecH265SplitMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecH265Split internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecH265SplitRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes, pts: moq.Timestamp?): kotlin.collections.List<moq.MuxContainerFrame>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCodecH265Split
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.MuxCodecH265Split
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecMp3ImportRef {
	fun demand(): moq.TrackDemand
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecMp3ImportRefMut : MuxCodecMp3ImportRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxCodecMp3Import internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecMp3ImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecMp3Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecMp3ImportRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireAudioConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, config: moq.HangCatalogAudioConfig): moq.MuxCodecMp3Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, config: moq.HangCatalogAudioConfig): moq.MuxCodecMp3Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, config: moq.HangCatalogAudioConfig): moq.MuxCodecMp3Import
	}
}
class MuxCodecOpusConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxCodecOpusConfig
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getSampleRateGet") val sampleRateGet: kotlin.UInt
	@kotlin.jvm.JvmName("sampleRateSet") fun sampleRateSet(value: kotlin.UInt)
	@get:kotlin.jvm.JvmName("getChannelCountGet") val channelCountGet: kotlin.UInt
	@kotlin.jvm.JvmName("channelCountSet") fun channelCountSet(value: kotlin.UInt)
	@get:kotlin.jvm.JvmName("getPreSkipGet") val preSkipGet: kotlin.UShort
	@kotlin.jvm.JvmName("preSkipSet") fun preSkipSet(value: kotlin.UShort)
	val outputGainGet: kotlin.Short
	fun outputGainSet(value: kotlin.Short)
	val mappingGet: moq.MuxCodecOpusMapping?
	fun mappingSet(value: moq.MuxCodecOpusMapping?)
	@kotlin.jvm.JvmName("withPreSkip") fun withPreSkip(preSkip: kotlin.UShort): moq.MuxCodecOpusConfig
	@kotlin.jvm.Throws(MuxCodecOpusErrorException::class) fun encode(): rust2.std.Bytes
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(sampleRate: kotlin.UInt, channelCount: kotlin.UInt): moq.MuxCodecOpusConfig
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxCodecOpusErrorException::class) fun parse(buf: rust2.std.Mut<rust2.std.Bytes>): moq.MuxCodecOpusConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecOpusImportRef {
	fun name(): BorrowedStr
	fun demand(): moq.TrackDemand
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecOpusImportRefMut : MuxCodecOpusImportRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxCodecOpusImport internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecOpusImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecOpusImport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecOpusImportRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireAudioConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, config: moq.HangCatalogAudioConfig): moq.MuxCodecOpusImport
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, config: moq.HangCatalogAudioConfig): moq.MuxCodecOpusImport
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, config: moq.HangCatalogAudioConfig): moq.MuxCodecOpusImport
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecVp8ImportRef {
	fun demand(): moq.TrackDemand
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecVp8ImportRefMut : MuxCodecVp8ImportRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
}
class BorrowedMuxCodecVp8Import internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecVp8ImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecVp8Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecVp8ImportRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun initialize(buf: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireVideoConfig
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, hint: moq.MuxCatalogVideoHint): moq.MuxCodecVp8Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, hint: moq.MuxCatalogVideoHint): moq.MuxCodecVp8Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, hint: moq.MuxCatalogVideoHint): moq.MuxCodecVp8Import
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecVp9ImportRef {
	fun demand(): moq.TrackDemand
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxCodecVp9ImportRefMut : MuxCodecVp9ImportRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
}
class BorrowedMuxCodecVp9Import internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxCodecVp9ImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxCodecVp9Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxCodecVp9ImportRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun initialize(buf: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireVideoConfig
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, hint: moq.MuxCatalogVideoHint): moq.MuxCodecVp9Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, hint: moq.MuxCatalogVideoHint): moq.MuxCodecVp9Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, hint: moq.MuxCatalogVideoHint): moq.MuxCodecVp9Import
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFlvImportRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFlvImportRefMut : MuxContainerFlvImportRef {}
class BorrowedMuxContainerFlvImport internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFlvImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFlvImport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFlvImportRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebase): moq.MuxContainerFlvImport
	fun withContainer(container: moq.HangCatalogContainer): moq.MuxContainerFlvImport
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFlvFinished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReserved): moq.MuxContainerFlvImport
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFlvImportExtraRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFlvImportExtraRefMut : MuxContainerFlvImportExtraRef {}
class BorrowedMuxContainerFlvImportExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFlvImportExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFlvImportExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFlvImportExtraRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExtra): moq.MuxContainerFlvImportExtra
	fun withContainer(container: moq.HangCatalogContainer): moq.MuxContainerFlvImportExtra
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFlvFinishedExtra
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExtra): moq.MuxContainerFlvImportExtra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFlvImportExtRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFlvImportExtRefMut : MuxContainerFlvImportExtRef {}
class BorrowedMuxContainerFlvImportExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFlvImportExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFlvImportExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFlvImportExtRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExt): moq.MuxContainerFlvImportExt
	fun withContainer(container: moq.HangCatalogContainer): moq.MuxContainerFlvImportExt
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFlvFinishedExt
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExt): moq.MuxContainerFlvImportExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFlvFinishedRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFlvFinishedRefMut : MuxContainerFlvFinishedRef {}
class BorrowedMuxContainerFlvFinished internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFlvFinishedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFlvFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFlvFinishedRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFlvFinishedExtraRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFlvFinishedExtraRefMut : MuxContainerFlvFinishedExtraRef {}
class BorrowedMuxContainerFlvFinishedExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFlvFinishedExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFlvFinishedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFlvFinishedExtraRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFlvFinishedExtRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFlvFinishedExtRefMut : MuxContainerFlvFinishedExtRef {}
class BorrowedMuxContainerFlvFinishedExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFlvFinishedExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFlvFinishedExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFlvFinishedExtRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4WireRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4WireRefMut : MuxContainerFmp4WireRef {}
class BorrowedMuxContainerFmp4Wire internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFmp4WireMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFmp4Wire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFmp4WireRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxContainerFmp4ErrorException::class) fun fromInit(initData: rust2.std.Bytes): moq.MuxContainerFmp4Wire
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4ErrorRef {
	fun clone(): MuxContainerFmp4Error
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4ErrorRefMut : MuxContainerFmp4ErrorRef {}
class BorrowedMuxContainerFmp4Error internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<MuxContainerFmp4Error>(ptr, len, node, epoch), MuxContainerFmp4ErrorRef {
	override fun toString(): kotlin.String
}
class BorrowedMuxContainerFmp4ErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<MuxContainerFmp4Error>(ptr, len, node, epoch), MuxContainerFmp4ErrorRefMut {
	override fun toString(): kotlin.String
}
class MuxContainerFmp4Error internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFmp4ErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4ImportRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4ImportRefMut : MuxContainerFmp4ImportRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut()
	@kotlin.jvm.Throws(MuxErrorException::class) fun rejoin()
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerFmp4Import internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFmp4ImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFmp4Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFmp4ImportRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebase): moq.MuxContainerFmp4Import
	fun withSelect(select: moq.MuxSelectBroadcast): moq.MuxContainerFmp4Import
	fun withCmaf(cmaf: kotlin.Boolean): moq.MuxContainerFmp4Import
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFmp4Finished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReserved): moq.MuxContainerFmp4Import
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4ImportExtraRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4ImportExtraRefMut : MuxContainerFmp4ImportExtraRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut()
	@kotlin.jvm.Throws(MuxErrorException::class) fun rejoin()
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerFmp4ImportExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFmp4ImportExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFmp4ImportExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFmp4ImportExtraRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExtra): moq.MuxContainerFmp4ImportExtra
	fun withSelect(select: moq.MuxSelectBroadcast): moq.MuxContainerFmp4ImportExtra
	fun withCmaf(cmaf: kotlin.Boolean): moq.MuxContainerFmp4ImportExtra
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFmp4FinishedExtra
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExtra): moq.MuxContainerFmp4ImportExtra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4ImportExtRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4ImportExtRefMut : MuxContainerFmp4ImportExtRef {
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut()
	@kotlin.jvm.Throws(MuxErrorException::class) fun rejoin()
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
}
class BorrowedMuxContainerFmp4ImportExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFmp4ImportExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFmp4ImportExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFmp4ImportExtRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExt): moq.MuxContainerFmp4ImportExt
	fun withSelect(select: moq.MuxSelectBroadcast): moq.MuxContainerFmp4ImportExt
	fun withCmaf(cmaf: kotlin.Boolean): moq.MuxContainerFmp4ImportExt
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFmp4FinishedExt
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExt): moq.MuxContainerFmp4ImportExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4FinishedRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4FinishedRefMut : MuxContainerFmp4FinishedRef {}
class BorrowedMuxContainerFmp4Finished internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFmp4FinishedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFmp4Finished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFmp4FinishedRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4FinishedExtraRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4FinishedExtraRefMut : MuxContainerFmp4FinishedExtraRef {}
class BorrowedMuxContainerFmp4FinishedExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFmp4FinishedExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFmp4FinishedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFmp4FinishedExtraRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4FinishedExtRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4FinishedExtRefMut : MuxContainerFmp4FinishedExtRef {}
class BorrowedMuxContainerFmp4FinishedExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFmp4FinishedExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFmp4FinishedExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFmp4FinishedExtRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4MuxerRef {
	@kotlin.jvm.JvmName("timescale-kotlin") fun timescale(): moq.Timescale
	@kotlin.jvm.JvmName("timescale") fun `timescale-java`(): moq.Timescale?
	@kotlin.jvm.Throws(MuxErrorException::class) fun init(): rust2.std.Bytes?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerFmp4MuxerRefMut : MuxContainerFmp4MuxerRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(group: moq.GroupConsumerRefMut): kotlin.collections.List<moq.MuxContainerFrame>
}
class BorrowedMuxContainerFmp4Muxer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerFmp4MuxerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerFmp4Muxer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerFmp4MuxerRefMut {
	override fun close()
	@kotlin.jvm.JvmName("withTimescale-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun withTimescale(timescale: moq.Timescale): moq.MuxContainerFmp4Muxer
	@kotlin.jvm.Throws(MuxErrorException::class) fun pictureSize(keyframe: moq.MuxContainerFrame): kotlin.Pair<kotlin.UInt, kotlin.UInt>?
	@kotlin.jvm.JvmName("fragment") @kotlin.jvm.Throws(MuxErrorException::class) fun fragment(sequence: kotlin.UInt, frames: kotlin.collections.List<moq.MuxContainerFrame>, end: moq.Timestamp?): rust2.std.Bytes
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun video(config: moq.HangCatalogVideoConfigRef): moq.MuxContainerFmp4Muxer
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun audio(config: moq.HangCatalogAudioConfigRef): moq.MuxContainerFmp4Muxer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMkvImportRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMkvImportRefMut : MuxContainerMkvImportRef {}
class BorrowedMuxContainerMkvImport internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerMkvImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerMkvImport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerMkvImportRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebase): moq.MuxContainerMkvImport
	fun withContainer(container: moq.HangCatalogContainer): moq.MuxContainerMkvImport
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerMkvFinished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReserved): moq.MuxContainerMkvImport
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMkvImportExtraRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMkvImportExtraRefMut : MuxContainerMkvImportExtraRef {}
class BorrowedMuxContainerMkvImportExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerMkvImportExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerMkvImportExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerMkvImportExtraRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExtra): moq.MuxContainerMkvImportExtra
	fun withContainer(container: moq.HangCatalogContainer): moq.MuxContainerMkvImportExtra
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerMkvFinishedExtra
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExtra): moq.MuxContainerMkvImportExtra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMkvImportExtRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMkvImportExtRefMut : MuxContainerMkvImportExtRef {}
class BorrowedMuxContainerMkvImportExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerMkvImportExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerMkvImportExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerMkvImportExtRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExt): moq.MuxContainerMkvImportExt
	fun withContainer(container: moq.HangCatalogContainer): moq.MuxContainerMkvImportExt
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerMkvFinishedExt
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExt): moq.MuxContainerMkvImportExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMkvFinishedRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMkvFinishedRefMut : MuxContainerMkvFinishedRef {}
class BorrowedMuxContainerMkvFinished internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerMkvFinishedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerMkvFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerMkvFinishedRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMkvFinishedExtraRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMkvFinishedExtraRefMut : MuxContainerMkvFinishedExtraRef {}
class BorrowedMuxContainerMkvFinishedExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerMkvFinishedExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerMkvFinishedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerMkvFinishedExtraRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMkvFinishedExtRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMkvFinishedExtRefMut : MuxContainerMkvFinishedExtRef {}
class BorrowedMuxContainerMkvFinishedExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerMkvFinishedExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerMkvFinishedExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerMkvFinishedExtRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMp4FinishRef {
	fun clone(): MuxContainerMp4Finish
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerMp4FinishRefMut : MuxContainerMp4FinishRef {}
class BorrowedMuxContainerMp4Finish internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerMp4FinishMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerMp4Finish internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerMp4FinishRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsExtRef {
	fun clone(): MuxContainerTsExt
	val mpegtsGet: moq.BorrowedMuxContainerTsMpegts
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsExtRefMut : MuxContainerTsExtRef {
	fun mpegtsSet(value: moq.MuxContainerTsMpegts)
}
class BorrowedMuxContainerTsExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsExtRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsMpegtsRef {
	fun clone(): MuxContainerTsMpegts
	@get:kotlin.jvm.JvmName("getMuxRateGet") val muxRateGet: kotlin.ULong?
	fun isEmpty(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsMpegtsRefMut : MuxContainerTsMpegtsRef {
	fun tracksSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.MuxContainerTsTrack>>)
	fun programDescriptorsSet(value: kotlin.collections.List<moq.MuxContainerTsDescriptor>)
	fun programSet(value: moq.MuxContainerTsProgram?)
	fun siSet(value: kotlin.collections.List<kotlin.Pair<kotlin.UShort, kotlin.collections.List<kotlin.Pair<kotlin.UByte, moq.MuxContainerTsSiEntry>>>>)
	@kotlin.jvm.JvmName("muxRateSet") fun muxRateSet(value: kotlin.ULong?)
	fun passthroughSet(value: moq.MuxContainerTsPassthroughTrack?)
}
class BorrowedMuxContainerTsMpegts internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsMpegtsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsMpegts internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsMpegtsRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val tracksGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.MuxContainerTsTrack>>
	val programDescriptorsGet: kotlin.collections.List<moq.MuxContainerTsDescriptor>
	val programGet: moq.MuxContainerTsProgram?
	val siGet: kotlin.collections.List<kotlin.Pair<kotlin.UShort, kotlin.collections.List<kotlin.Pair<kotlin.UByte, moq.MuxContainerTsSiEntry>>>>
	val passthroughGet: moq.MuxContainerTsPassthroughTrack?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsMpegts
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(StringException::class) fun deserialize(deserializer: moq.Json): moq.MuxContainerTsMpegts
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughTrackRef {
	fun clone(): MuxContainerTsPassthroughTrack
	@get:kotlin.jvm.JvmName("getPcrPidGet") val pcrPidGet: kotlin.UShort?
	val randomAccessGet: kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughTrackRefMut : MuxContainerTsPassthroughTrackRef {
	fun trackSet(value: rust2.std.Str)
	@kotlin.jvm.JvmName("pcrPidSet") fun pcrPidSet(value: kotlin.UShort?)
	fun randomAccessSet(value: kotlin.Boolean)
}
class BorrowedMuxContainerTsPassthroughTrack internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsPassthroughTrackMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsPassthroughTrack internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsPassthroughTrackRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val trackGet: rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: rust2.std.Str): moq.MuxContainerTsPassthroughTrack
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPesPacketRef {
	fun clone(): MuxContainerTsPesPacket
	@get:kotlin.jvm.JvmName("getStreamTypeGet") val streamTypeGet: kotlin.UByte
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPesPacketRefMut : MuxContainerTsPesPacketRef {
	@kotlin.jvm.JvmName("streamTypeSet") fun streamTypeSet(value: kotlin.UByte)
}
class BorrowedMuxContainerTsPesPacket internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsPesPacketMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsPesPacket internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsPesPacketRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsPesPacket
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(streamType: kotlin.UByte): moq.MuxContainerTsPesPacket
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsProgramRef {
	fun clone(): MuxContainerTsProgram
	@get:kotlin.jvm.JvmName("getTransportStreamIdGet") val transportStreamIdGet: kotlin.UShort
	@get:kotlin.jvm.JvmName("getProgramNumberGet") val programNumberGet: kotlin.UShort
	@get:kotlin.jvm.JvmName("getPmtPidGet") val pmtPidGet: kotlin.UShort
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsProgramRefMut : MuxContainerTsProgramRef {
	@kotlin.jvm.JvmName("transportStreamIdSet") fun transportStreamIdSet(value: kotlin.UShort)
	@kotlin.jvm.JvmName("programNumberSet") fun programNumberSet(value: kotlin.UShort)
	@kotlin.jvm.JvmName("pmtPidSet") fun pmtPidSet(value: kotlin.UShort)
}
class BorrowedMuxContainerTsProgram internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsProgramMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsProgram internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsProgramRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsProgram
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsSiEntryRef {
	fun clone(): MuxContainerTsSiEntry
	val intervalGet: rust2.std.Duration?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsSiEntryRefMut : MuxContainerTsSiEntryRef {
	fun trackSet(value: rust2.std.Str)
	fun intervalSet(value: rust2.std.Duration?)
}
class BorrowedMuxContainerTsSiEntry internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsSiEntryMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsSiEntry internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsSiEntryRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val trackGet: rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsSiEntry
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsTrackRef {
	fun clone(): MuxContainerTsTrack
	@get:kotlin.jvm.JvmName("getPidGet") val pidGet: kotlin.UShort
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsTrackRefMut : MuxContainerTsTrackRef {
	@kotlin.jvm.JvmName("pidSet") fun pidSet(value: kotlin.UShort)
	fun descriptorsSet(value: kotlin.collections.List<moq.MuxContainerTsDescriptor>)
	fun verbatimSet(value: moq.MuxContainerTsVerbatim?)
	fun pesPacketSet(value: moq.MuxContainerTsPesPacket?)
}
class BorrowedMuxContainerTsTrack internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsTrackMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsTrack internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsTrackRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val descriptorsGet: kotlin.collections.List<moq.MuxContainerTsDescriptor>
	val verbatimGet: moq.MuxContainerTsVerbatim?
	val pesPacketGet: moq.MuxContainerTsPesPacket?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsTrack
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(pid: kotlin.UShort): moq.MuxContainerTsTrack
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsVerbatimRef {
	fun clone(): MuxContainerTsVerbatim
	@get:kotlin.jvm.JvmName("getStreamTypeGet") val streamTypeGet: kotlin.UByte
	val framingGet: moq.MuxContainerTsFraming
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsVerbatimRefMut : MuxContainerTsVerbatimRef {
	@kotlin.jvm.JvmName("streamTypeSet") fun streamTypeSet(value: kotlin.UByte)
	fun framingSet(value: moq.MuxContainerTsFraming)
}
class BorrowedMuxContainerTsVerbatim internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsVerbatimMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsVerbatim internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsVerbatimRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsVerbatim
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(streamType: kotlin.UByte, framing: moq.MuxContainerTsFraming): moq.MuxContainerTsVerbatim
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsErrorRef {
	fun clone(): MuxContainerTsError
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsErrorRefMut : MuxContainerTsErrorRef {}
class BorrowedMuxContainerTsError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<MuxContainerTsError>(ptr, len, node, epoch), MuxContainerTsErrorRef {
	override fun toString(): kotlin.String
}
class BorrowedMuxContainerTsErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<MuxContainerTsError>(ptr, len, node, epoch), MuxContainerTsErrorRefMut {
	override fun toString(): kotlin.String
}
class MuxContainerTsError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsExportConsumerRef {
	fun stats(): moq.MuxContainerTsStatsExport
	@kotlin.jvm.JvmName("discontinuity") fun discontinuity(): kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsExportConsumerRefMut : MuxContainerTsExportConsumerRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MuxContainerFrame?
}
class BorrowedMuxContainerTsExportConsumer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsExportConsumerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsExportConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsExportConsumerRefMut {
	override fun close()
	@kotlin.jvm.JvmName("withMuxRate") fun withMuxRate(muxRate: kotlin.ULong): moq.MuxContainerTsExportConsumer
	@kotlin.jvm.Throws(MuxErrorException::class) fun follow(broadcast: moq.BroadcastConsumer, catalog: moq.MuxCatalogConsumer): moq.MuxContainerTsExportConsumer
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MuxContainerFrame>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(source: moq.MuxSource, catalog: moq.MuxCatalogConsumer, delay: rust2.std.Duration): moq.MuxContainerTsExportConsumer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsFollowerRef {
	fun export(): moq.BorrowedMuxContainerTsExportConsumer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsFollowerRefMut : MuxContainerTsFollowerRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MuxContainerFrame?
}
class BorrowedMuxContainerTsFollower internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsFollowerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsFollower internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsFollowerRefMut {
	override fun close()
	fun withFollow(follow: rust2.std.Duration): moq.MuxContainerTsFollower
	fun withStitch(stitch: kotlin.Boolean): moq.MuxContainerTsFollower
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MuxContainerFrame>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(export: moq.MuxContainerTsExportConsumer): moq.MuxContainerTsFollower
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsFollowerReleaseRef {
	fun export(): moq.BorrowedMuxContainerTsRelease
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsFollowerReleaseRefMut : MuxContainerTsFollowerReleaseRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MuxContainerFrame?
}
class BorrowedMuxContainerTsFollowerRelease internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsFollowerReleaseMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsFollowerRelease internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsFollowerReleaseRefMut {
	override fun close()
	fun withFollow(follow: rust2.std.Duration): moq.MuxContainerTsFollowerRelease
	fun withStitch(stitch: kotlin.Boolean): moq.MuxContainerTsFollowerRelease
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MuxContainerFrame>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(export: moq.MuxContainerTsRelease): moq.MuxContainerTsFollowerRelease
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughRef {
	fun track(): BorrowedStr
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughRefMut : MuxContainerTsPassthroughRef {}
class BorrowedMuxContainerTsPassthrough internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsPassthroughMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsPassthrough internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsPassthroughRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExt): moq.MuxContainerTsPassthrough
	@kotlin.jvm.JvmName("withPcrPid") fun withPcrPid(pid: kotlin.UShort): moq.MuxContainerTsPassthrough
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerTsPassthroughFinished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExt): moq.MuxContainerTsPassthrough
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughUnitRef {
	fun track(): BorrowedStr
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughUnitRefMut : MuxContainerTsPassthroughUnitRef {}
class BorrowedMuxContainerTsPassthroughUnit internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsPassthroughUnitMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsPassthroughUnit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsPassthroughUnitRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebase): moq.MuxContainerTsPassthroughUnit
	@kotlin.jvm.JvmName("withPcrPid") fun withPcrPid(pid: kotlin.UShort): moq.MuxContainerTsPassthroughUnit
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerTsPassthroughFinishedUnit
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReserved): moq.MuxContainerTsPassthroughUnit
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughExtraRef {
	fun track(): BorrowedStr
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughExtraRefMut : MuxContainerTsPassthroughExtraRef {}
class BorrowedMuxContainerTsPassthroughExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsPassthroughExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsPassthroughExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsPassthroughExtraRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExtra): moq.MuxContainerTsPassthroughExtra
	@kotlin.jvm.JvmName("withPcrPid") fun withPcrPid(pid: kotlin.UShort): moq.MuxContainerTsPassthroughExtra
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerTsPassthroughFinishedExtra
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExtra): moq.MuxContainerTsPassthroughExtra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsProgramsRef {
	fun stats(): moq.MuxContainerTsStatsSnapshot
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsProgramsRefMut : MuxContainerTsProgramsRef {}
class BorrowedMuxContainerTsPrograms internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsProgramsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsPrograms internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsProgramsRefMut {
	override fun close()
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun finish(): moq.MuxContainerTsProgramsFinished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(origin: moq.OriginProducer, name: moq.Path, config: moq.MuxCatalogConfig): moq.MuxContainerTsPrograms
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsReleaseRef {
	@kotlin.jvm.JvmName("dropped") fun dropped(): kotlin.ULong
	fun drift(): kotlin.Double?
	@kotlin.jvm.JvmName("outOfTolerance") fun outOfTolerance(): kotlin.ULong
	fun stats(): moq.MuxContainerTsStatsRelease
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsReleaseRefMut : MuxContainerTsReleaseRef {
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MuxContainerFrame?
}
class BorrowedMuxContainerTsRelease internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsReleaseMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsRelease internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsReleaseRefMut {
	override fun close()
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MuxContainerFrame>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) suspend fun new(source: moq.MuxSource, catalogFormat: moq.MuxCatalogCatalogFormat, delay: rust2.std.Duration): moq.MuxContainerTsRelease
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsRepublishRef {
	fun broadcast(): moq.BorrowedBroadcastProducer
	fun catalog(): moq.BorrowedMuxCatalogProducerExt
	fun identity(): moq.Identity
	fun stats(): moq.MuxContainerTsStatsSnapshot
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsRepublishRefMut : MuxContainerTsRepublishRef {}
class BorrowedMuxContainerTsRepublish internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsRepublishMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsRepublish internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsRepublishRefMut {
	override fun close()
	@kotlin.jvm.JvmName("withProgram") fun withProgram(program: kotlin.UShort): moq.MuxContainerTsRepublish
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun decode(data: rust2.std.Bytes): moq.MuxContainerTsRepublished?
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun finish(): moq.MuxContainerTsRepublishFinished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun new(origin: moq.OriginProducer, name: moq.Path, identity: moq.Identity, config: moq.MuxCatalogConfig): moq.MuxContainerTsRepublish
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsRepublishedRef {
	fun clone(): MuxContainerTsRepublished
	val stepGet: moq.MuxContainerTsStep
	val statsGet: moq.BorrowedMuxContainerTsStatsSnapshot
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsRepublishedRefMut : MuxContainerTsRepublishedRef {
	fun stepSet(value: moq.MuxContainerTsStep)
	fun statsSet(value: moq.MuxContainerTsStatsSnapshot)
}
class BorrowedMuxContainerTsRepublished internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsRepublishedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsRepublished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsRepublishedRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsImportRef {
	fun stats(): moq.MuxContainerTsStatsSnapshot
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsImportRefMut : MuxContainerTsImportRef {}
class BorrowedMuxContainerTsImport internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsImportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsImport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsImportRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebase): moq.MuxContainerTsImport
	@kotlin.jvm.JvmName("withProgram") fun withProgram(program: kotlin.UShort): moq.MuxContainerTsImport
	fun withContainer(container: moq.HangCatalogContainer): moq.MuxContainerTsImport
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun finish(): moq.MuxContainerTsFinished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReserved): moq.MuxContainerTsImport
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsImportExtraRef {
	fun stats(): moq.MuxContainerTsStatsSnapshot
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsImportExtraRefMut : MuxContainerTsImportExtraRef {}
class BorrowedMuxContainerTsImportExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsImportExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsImportExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsImportExtraRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExtra): moq.MuxContainerTsImportExtra
	@kotlin.jvm.JvmName("withProgram") fun withProgram(program: kotlin.UShort): moq.MuxContainerTsImportExtra
	fun withContainer(container: moq.HangCatalogContainer): moq.MuxContainerTsImportExtra
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun finish(): moq.MuxContainerTsFinishedExtra
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExtra): moq.MuxContainerTsImportExtra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsImportExtRef {
	fun stats(): moq.MuxContainerTsStatsSnapshot
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsImportExtRefMut : MuxContainerTsImportExtRef {}
class BorrowedMuxContainerTsImportExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsImportExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsImportExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsImportExtRefMut {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExt): moq.MuxContainerTsImportExt
	@kotlin.jvm.JvmName("withProgram") fun withProgram(program: kotlin.UShort): moq.MuxContainerTsImportExt
	fun withContainer(container: moq.HangCatalogContainer): moq.MuxContainerTsImportExt
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun finish(): moq.MuxContainerTsFinishedExt
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExt): moq.MuxContainerTsImportExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsFinishedRef {
	fun stats(): moq.MuxContainerTsStatsSnapshot
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsFinishedRefMut : MuxContainerTsFinishedRef {}
class BorrowedMuxContainerTsFinished internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsFinishedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsFinishedRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsFinishedExtraRef {
	fun stats(): moq.MuxContainerTsStatsSnapshot
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsFinishedExtraRefMut : MuxContainerTsFinishedExtraRef {}
class BorrowedMuxContainerTsFinishedExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsFinishedExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsFinishedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsFinishedExtraRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsFinishedExtRef {
	fun stats(): moq.MuxContainerTsStatsSnapshot
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsFinishedExtRefMut : MuxContainerTsFinishedExtRef {}
class BorrowedMuxContainerTsFinishedExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsFinishedExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsFinishedExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsFinishedExtRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportContainerFinishedRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportContainerFinishedRefMut : MuxImportContainerFinishedRef {}
class BorrowedMuxImportContainerFinished internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportContainerFinishedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportContainerFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportContainerFinishedRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportContainerFinishedExtraRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportContainerFinishedExtraRefMut : MuxImportContainerFinishedExtraRef {}
class BorrowedMuxImportContainerFinishedExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportContainerFinishedExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportContainerFinishedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportContainerFinishedExtraRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportContainerFinishedExtRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportContainerFinishedExtRefMut : MuxImportContainerFinishedExtRef {}
class BorrowedMuxImportContainerFinishedExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportContainerFinishedExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportContainerFinishedExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportContainerFinishedExtRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportTrackFinishedRef {
	fun name(): BorrowedStr
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxImportTrackFinishedRefMut : MuxImportTrackFinishedRef {}
class BorrowedMuxImportTrackFinished internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxImportTrackFinishedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxImportTrackFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxImportTrackFinishedRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxCodecAacAdtsHeader internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxCodecAacAdtsHeader
	@get:kotlin.jvm.JvmName("getObjectTypeGet") val objectTypeGet: kotlin.UByte
	@kotlin.jvm.JvmName("objectTypeSet") fun objectTypeSet(value: kotlin.UByte)
	@get:kotlin.jvm.JvmName("getSampleRateGet") val sampleRateGet: kotlin.UInt
	@kotlin.jvm.JvmName("sampleRateSet") fun sampleRateSet(value: kotlin.UInt)
	@get:kotlin.jvm.JvmName("getChannelConfigGet") val channelConfigGet: kotlin.UByte
	@kotlin.jvm.JvmName("channelConfigSet") fun channelConfigSet(value: kotlin.UByte)
	@get:kotlin.jvm.JvmName("getBlocksGet") val blocksGet: kotlin.UByte
	@kotlin.jvm.JvmName("blocksSet") fun blocksSet(value: kotlin.UByte)
	@kotlin.jvm.Throws(MuxCodecAacAdtsErrorException::class) fun payload(packet: rust2.std.Bytes): rust2.std.Bytes
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxCodecAacAdtsErrorException::class) fun parse(data: rust2.std.Bytes): moq.MuxCodecAacAdtsHeader
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughFinishedRef {
	fun track(): BorrowedStr
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughFinishedRefMut : MuxContainerTsPassthroughFinishedRef {}
class BorrowedMuxContainerTsPassthroughFinished internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsPassthroughFinishedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsPassthroughFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsPassthroughFinishedRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughFinishedUnitRef {
	fun track(): BorrowedStr
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughFinishedUnitRefMut : MuxContainerTsPassthroughFinishedUnitRef {}
class BorrowedMuxContainerTsPassthroughFinishedUnit internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsPassthroughFinishedUnitMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsPassthroughFinishedUnit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsPassthroughFinishedUnitRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughFinishedExtraRef {
	fun track(): BorrowedStr
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsPassthroughFinishedExtraRefMut : MuxContainerTsPassthroughFinishedExtraRef {}
class BorrowedMuxContainerTsPassthroughFinishedExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsPassthroughFinishedExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsPassthroughFinishedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsPassthroughFinishedExtraRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsProgramsFinishedRef {
	fun broadcasts(): kotlin.collections.List<moq.BroadcastProducer>
	fun stats(): moq.MuxContainerTsStatsSnapshot
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsProgramsFinishedRefMut : MuxContainerTsProgramsFinishedRef {}
class BorrowedMuxContainerTsProgramsFinished internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsProgramsFinishedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsProgramsFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsProgramsFinishedRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsRepublishFinishedRef {
	fun broadcast(): moq.BorrowedBroadcastProducer
	fun stats(): moq.MuxContainerTsStatsSnapshot
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsRepublishFinishedRefMut : MuxContainerTsRepublishFinishedRef {}
class BorrowedMuxContainerTsRepublishFinished internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsRepublishFinishedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsRepublishFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsRepublishFinishedRefMut {
	override fun close()
	fun abort(err: moq.Error)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsStatsReportRef {
	fun clone(): MuxContainerTsStatsReport
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsStatsReportRefMut : MuxContainerTsStatsReportRef {
	fun mpegtsSet(value: moq.MuxContainerTsStatsSnapshot?)
	fun releaseSet(value: moq.MuxContainerTsStatsRelease?)
}
class BorrowedMuxContainerTsStatsReport internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsStatsReportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsStatsReport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsStatsReportRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val mpegtsGet: moq.MuxContainerTsStatsSnapshot?
	val releaseGet: moq.MuxContainerTsStatsRelease?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsReport
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsStatsSnapshotRef {
	fun clone(): MuxContainerTsStatsSnapshot
	@get:kotlin.jvm.JvmName("getCrcErrorGet") val crcErrorGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getTsSyncLossGet") val tsSyncLossGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getSyncByteErrorGet") val syncByteErrorGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getPatErrorGet") val patErrorGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getContinuityCountErrorGet") val continuityCountErrorGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getPmtErrorGet") val pmtErrorGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getTransportErrorGet") val transportErrorGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getPcrRepetitionErrorGet") val pcrRepetitionErrorGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getPcrDiscontinuityIndicatorErrorGet") val pcrDiscontinuityIndicatorErrorGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getPtsErrorGet") val ptsErrorGet: kotlin.ULong
	fun isEmpty(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsStatsSnapshotRefMut : MuxContainerTsStatsSnapshotRef {
	fun streamsSet(value: kotlin.collections.List<kotlin.Pair<kotlin.UShort, moq.MuxContainerTsStatsStream>>)
	@kotlin.jvm.JvmName("crcErrorSet") fun crcErrorSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("tsSyncLossSet") fun tsSyncLossSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("syncByteErrorSet") fun syncByteErrorSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("patErrorSet") fun patErrorSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("continuityCountErrorSet") fun continuityCountErrorSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("pmtErrorSet") fun pmtErrorSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("transportErrorSet") fun transportErrorSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("pcrRepetitionErrorSet") fun pcrRepetitionErrorSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("pcrDiscontinuityIndicatorErrorSet") fun pcrDiscontinuityIndicatorErrorSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("ptsErrorSet") fun ptsErrorSet(value: kotlin.ULong)
}
class BorrowedMuxContainerTsStatsSnapshot internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsStatsSnapshotMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsStatsSnapshot internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsStatsSnapshotRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val streamsGet: kotlin.collections.List<kotlin.Pair<kotlin.UShort, moq.MuxContainerTsStatsStream>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsSnapshot
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsStatsStreamRef {
	fun clone(): MuxContainerTsStatsStream
	val classGet: moq.MuxContainerTsStatsClass
	@get:kotlin.jvm.JvmName("getUnitsGet") val unitsGet: kotlin.ULong
	val quietGet: rust2.std.Duration?
	@get:kotlin.jvm.JvmName("getResyncsGet") val resyncsGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getDiscardedGet") val discardedGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getUnconfirmedGet") val unconfirmedGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getDamagedGet") val damagedGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getUnplacedGet") val unplacedGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getRefusedGet") val refusedGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getContinuityCountErrorGet") val continuityCountErrorGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getTransportErrorGet") val transportErrorGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getPtsErrorGet") val ptsErrorGet: kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsStatsStreamRefMut : MuxContainerTsStatsStreamRef {
	fun trackSet(value: rust2.std.Str)
	fun classSet(value: moq.MuxContainerTsStatsClass)
	@kotlin.jvm.JvmName("unitsSet") fun unitsSet(value: kotlin.ULong)
	fun quietSet(value: rust2.std.Duration?)
	@kotlin.jvm.JvmName("resyncsSet") fun resyncsSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("discardedSet") fun discardedSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("unconfirmedSet") fun unconfirmedSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("damagedSet") fun damagedSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("unplacedSet") fun unplacedSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("refusedSet") fun refusedSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("continuityCountErrorSet") fun continuityCountErrorSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("transportErrorSet") fun transportErrorSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("ptsErrorSet") fun ptsErrorSet(value: kotlin.ULong)
}
class BorrowedMuxContainerTsStatsStream internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsStatsStreamMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsStatsStream internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsStatsStreamRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val trackGet: rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsStream
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsStatsExportRef {
	fun clone(): MuxContainerTsStatsExport
	val releaseGet: moq.BorrowedMuxContainerTsStatsRelease
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsStatsExportRefMut : MuxContainerTsStatsExportRef {
	fun streamsSet(value: kotlin.collections.List<kotlin.Pair<kotlin.UShort, moq.MuxContainerTsStatsStream>>)
	fun releaseSet(value: moq.MuxContainerTsStatsRelease)
}
class BorrowedMuxContainerTsStatsExport internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsStatsExportMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsStatsExport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsStatsExportRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val streamsGet: kotlin.collections.List<kotlin.Pair<kotlin.UShort, moq.MuxContainerTsStatsStream>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsExport
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsStatsReleaseRef {
	fun clone(): MuxContainerTsStatsRelease
	@get:kotlin.jvm.JvmName("getDroppedGet") val droppedGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getTrimmedGet") val trimmedGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getGapsGet") val gapsGet: kotlin.ULong
	val marginGet: kotlin.Long?
	val offsetGet: kotlin.Long?
	val driftGet: kotlin.Double?
	@get:kotlin.jvm.JvmName("getOutOfToleranceGet") val outOfToleranceGet: kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsStatsReleaseRefMut : MuxContainerTsStatsReleaseRef {
	@kotlin.jvm.JvmName("droppedSet") fun droppedSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("trimmedSet") fun trimmedSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("gapsSet") fun gapsSet(value: kotlin.ULong)
	fun marginSet(value: kotlin.Long?)
	fun offsetSet(value: kotlin.Long?)
	fun driftSet(value: kotlin.Double?)
	@kotlin.jvm.JvmName("outOfToleranceSet") fun outOfToleranceSet(value: kotlin.ULong)
}
class BorrowedMuxContainerTsStatsRelease internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsStatsReleaseMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsStatsRelease internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsStatsReleaseRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsRelease
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsStatsLogRef {
	fun finish(latest: moq.MuxContainerTsStatsSnapshotRef)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MuxContainerTsStatsLogRefMut : MuxContainerTsStatsLogRef {
	fun sample(latest: moq.MuxContainerTsStatsSnapshot)
}
class BorrowedMuxContainerTsStatsLog internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMuxContainerTsStatsLogMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MuxContainerTsStatsLog internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MuxContainerTsStatsLogRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsLog
		@kotlin.jvm.JvmStatic val INTERVAL: rust2.std.Duration
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioAddrsRef {
	fun clone(): MoqTokioAddrs
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioAddrsRefMut : MoqTokioAddrsRef {}
class BorrowedMoqTokioAddrs internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioAddrsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioAddrs internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioAddrsRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun or(addr: moq.MoqTokioConnectAddr): moq.MoqTokioAddrs
	fun asSlice(): kotlin.collections.List<moq.MoqTokioConnectAddr>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(addr: moq.MoqTokioConnectAddr): moq.MoqTokioAddrs
		@kotlin.jvm.JvmStatic fun collect(urls: kotlin.collections.List<moq.MoqTokioConnectAddr>): moq.MoqTokioAddrs?
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioCliDeprecatedRef {
	fun clone(): MoqTokioCliDeprecated
	fun isEmpty(): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioCliDeprecatedRefMut : MoqTokioCliDeprecatedRef {
	fun extend(other: moq.MoqTokioCliDeprecated)
}
class BorrowedMoqTokioCliDeprecated internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<MoqTokioCliDeprecated>(ptr, len, node, epoch), MoqTokioCliDeprecatedRef {
	override fun toString(): kotlin.String
}
class BorrowedMoqTokioCliDeprecatedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<MoqTokioCliDeprecated>(ptr, len, node, epoch), MoqTokioCliDeprecatedRefMut {
	override fun toString(): kotlin.String
}
class MoqTokioCliDeprecated internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioCliDeprecatedRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun flag(old: rust2.std.Str, env: rust2.std.Str?, new: rust2.std.Str)
	fun changed(old: rust2.std.Str, env: rust2.std.Str?, new: rust2.std.Str, note: rust2.std.Str)
	fun removed(old: rust2.std.Str, env: rust2.std.Str?, note: rust2.std.Str)
	fun toml(old: rust2.std.Str, new: rust2.std.Str, note: rust2.std.Str?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioCliDeprecated
	}
}
class MoqTokioCliBound internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioCliBound
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic val NONE: moq.MoqTokioCliBound
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioHoldRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioHoldRefMut : MoqTokioHoldRef {}
class BorrowedMoqTokioHold internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioHoldMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioHold internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioHoldRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioTcpTlsAcceptorRef {
	fun clone(): MoqTokioTcpTlsAcceptor
	fun config(): moq.RustlsServerConfig
	fun offered(alpns: kotlin.collections.List<rust2.std.Bytes>): kotlin.Boolean
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioTcpTlsAcceptorRefMut : MoqTokioTcpTlsAcceptorRef {}
class BorrowedMoqTokioTcpTlsAcceptor internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioTcpTlsAcceptorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioTcpTlsAcceptor internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioTcpTlsAcceptorRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioAcceptHealthRef {
	fun clone(): MoqTokioAcceptHealth
	fun listener(): BorrowedStr
	fun accepted()
	fun failed(err: moq.IoErrorRef): rust2.std.Duration?
	@kotlin.jvm.JvmName("failures") fun failures(failure: moq.MoqTokioAcceptFailure): kotlin.ULong
	fun stalled(): rust2.std.Duration?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioAcceptHealthRefMut : MoqTokioAcceptHealthRef {}
class BorrowedMoqTokioAcceptHealth internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioAcceptHealthMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioAcceptHealth internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioAcceptHealthRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(listener: rust2.std.StaticStr): moq.MoqTokioAcceptHealth
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqJsonTimedCatalogExtraRef {
	fun clone(): MoqJsonTimedCatalogExtra
	val valueGet: moq.BorrowedHangCatalog_Extra
	val atGet: moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqJsonTimedCatalogExtraRefMut : MoqJsonTimedCatalogExtraRef {
	fun valueSet(value: moq.HangCatalog_Extra)
	fun atSet(value: moq.Timestamp)
}
class BorrowedMoqJsonTimedCatalogExtra internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqJsonTimedCatalogExtraMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqJsonTimedCatalogExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqJsonTimedCatalogExtraRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: moq.HangCatalog_Extra, at: moq.Timestamp): moq.MoqJsonTimedCatalogExtra
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqJsonTimedCatalogExtRef {
	fun clone(): MoqJsonTimedCatalogExt
	val valueGet: moq.BorrowedHangCatalogExt
	val atGet: moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqJsonTimedCatalogExtRefMut : MoqJsonTimedCatalogExtRef {
	fun valueSet(value: moq.HangCatalogExt)
	fun atSet(value: moq.Timestamp)
}
class BorrowedMoqJsonTimedCatalogExt internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqJsonTimedCatalogExtMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqJsonTimedCatalogExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqJsonTimedCatalogExtRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: moq.HangCatalogExt, at: moq.Timestamp): moq.MoqJsonTimedCatalogExt
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqJsonTimedCatalogRef {
	fun clone(): MoqJsonTimedCatalog
	val valueGet: moq.BorrowedHangCatalog
	val atGet: moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqJsonTimedCatalogRefMut : MoqJsonTimedCatalogRef {
	fun valueSet(value: moq.HangCatalog)
	fun atSet(value: moq.Timestamp)
}
class BorrowedMoqJsonTimedCatalog internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqJsonTimedCatalogMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqJsonTimedCatalog internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqJsonTimedCatalogRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: moq.HangCatalog, at: moq.Timestamp): moq.MoqJsonTimedCatalog
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqJsonTimedJsonRef {
	fun clone(): MoqJsonTimedJson
	val valueGet: moq.BorrowedJson
	val atGet: moq.Timestamp
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqJsonTimedJsonRefMut : MoqJsonTimedJsonRef {
	fun valueSet(value: moq.Json)
	fun atSet(value: moq.Timestamp)
}
class BorrowedMoqJsonTimedJson internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqJsonTimedJsonMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqJsonTimedJson internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqJsonTimedJsonRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: moq.Json, at: moq.Timestamp): moq.MoqJsonTimedJson
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsClientConfigRef {
	fun clone(): RustlsClientConfig
	val checkSelectedAlpnGet: kotlin.Boolean
	val resumptionGet: moq.BorrowedRustlsClientResumption
	@get:kotlin.jvm.JvmName("getMaxFragmentSizeGet") val maxFragmentSizeGet: rust2.std.USize?
	val clientAuthCertResolverGet: moq.RustlsResolvesClientCert
	val enableSniGet: kotlin.Boolean
	val keyLogGet: moq.RustlsKeyLog
	val enableSecretExtractionGet: kotlin.Boolean
	val enableEarlyDataGet: kotlin.Boolean
	val requireEmsGet: kotlin.Boolean
	val timeProviderGet: moq.RustlsTimeProvider
	val certDecompressorsGet: kotlin.collections.List<moq.RustlsCertDecompressor>
	val certCompressorsGet: kotlin.collections.List<moq.RustlsCertCompressor>
	val certCompressionCacheGet: moq.RustlsCompressionCache
	val sendTicketRequestGet: moq.RustlsClientTicketRequest?
	fun fips(): kotlin.Boolean
	fun cryptoProvider(): moq.RustlsCryptoProvider
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsClientConfigRefMut : RustlsClientConfigRef {
	fun alpnProtocolsSet(value: kotlin.collections.List<rust2.std.Bytes>)
	fun checkSelectedAlpnSet(value: kotlin.Boolean)
	fun resumptionSet(value: moq.RustlsClientResumption)
	@kotlin.jvm.JvmName("maxFragmentSizeSet") fun maxFragmentSizeSet(value: rust2.std.USize?)
	fun clientAuthCertResolverSet(value: moq.RustlsResolvesClientCert)
	fun enableSniSet(value: kotlin.Boolean)
	fun keyLogSet(value: moq.RustlsKeyLog)
	fun enableSecretExtractionSet(value: kotlin.Boolean)
	fun enableEarlyDataSet(value: kotlin.Boolean)
	fun requireEmsSet(value: kotlin.Boolean)
	fun timeProviderSet(value: moq.RustlsTimeProvider)
	fun certDecompressorsSet(value: kotlin.collections.List<moq.RustlsCertDecompressor>)
	fun certCompressorsSet(value: kotlin.collections.List<moq.RustlsCertCompressor>)
	fun certCompressionCacheSet(value: moq.RustlsCompressionCache)
	fun sendTicketRequestSet(value: moq.RustlsClientTicketRequest?)
}
class BorrowedRustlsClientConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedRustlsClientConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class RustlsClientConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, RustlsClientConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	val alpnProtocolsGet: kotlin.collections.List<rust2.std.Bytes>
	fun dangerous(): moq.RustlsClientDangerDangerousClientConfig
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsRootCertStoreRef {
	fun clone(): RustlsRootCertStore
	fun subjects(): kotlin.collections.List<moq.RustlsDistinguishedName>
	fun isEmpty(): kotlin.Boolean
	@kotlin.jvm.JvmName("len-kotlin") fun len(): rust2.std.USize
	@kotlin.jvm.JvmName("len") fun `len-java`(): rust2.std.USize?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsRootCertStoreRefMut : RustlsRootCertStoreRef {
	fun rootsSet(value: kotlin.collections.List<moq.RustlsPkiTypesTrustAnchor>)
	fun addParsableCertificates(derCerts: kotlin.collections.List<moq.RustlsPkiTypesCertificateDer>): kotlin.Pair<rust2.std.USize, rust2.std.USize>
	@kotlin.jvm.Throws(StringException::class) fun add(der: moq.RustlsPkiTypesCertificateDer)
}
class BorrowedRustlsRootCertStore internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedRustlsRootCertStoreMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class RustlsRootCertStore internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, RustlsRootCertStoreRefMut {
	override fun close()
	fun debug(): kotlin.String
	val rootsGet: kotlin.collections.List<moq.RustlsPkiTypesTrustAnchor>
	companion object {
		@kotlin.jvm.JvmStatic fun empty(): moq.RustlsRootCertStore
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsPkiTypesCertificateDerRef {
	fun clone(): RustlsPkiTypesCertificateDer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsPkiTypesCertificateDerRefMut : RustlsPkiTypesCertificateDerRef {}
class BorrowedRustlsPkiTypesCertificateDer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedRustlsPkiTypesCertificateDerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class RustlsPkiTypesCertificateDer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, RustlsPkiTypesCertificateDerRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun intoOwned(): moq.RustlsPkiTypesCertificateDer
	companion object {
		@kotlin.jvm.JvmStatic fun fromSlice(bytes: rust2.std.StaticBytes): moq.RustlsPkiTypesCertificateDer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioConnectResolvedRef {
	fun clone(): MoqTokioConnectResolved
	val bindGet: rust2.std.SocketAddr
	val raceGet: rust2.std.Duration
	val resolutionDelayGet: rust2.std.Duration
	val timeoutGet: rust2.std.Duration?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioConnectResolvedRefMut : MoqTokioConnectResolvedRef {
	fun bindSet(value: rust2.std.SocketAddr)
	fun raceSet(value: rust2.std.Duration)
	fun resolutionDelaySet(value: rust2.std.Duration)
	fun timeoutSet(value: rust2.std.Duration?)
}
class BorrowedMoqTokioConnectResolved internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioConnectResolvedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioConnectResolved internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioConnectResolvedRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioConnectionHandoverRef {
	fun clone(): MoqTokioConnectionHandover
	val redirectGet: moq.MoqTokioRedirect
	val handoverGet: moq.TokioDuration?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioConnectionHandoverRefMut : MoqTokioConnectionHandoverRef {
	fun redirectSet(value: moq.MoqTokioRedirect)
	fun handoverSet(value: moq.TokioDuration?)
}
class BorrowedMoqTokioConnectionHandover internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioConnectionHandoverMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioConnectionHandover internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioConnectionHandoverRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioConnectionHandover
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioWebsocketConfigRef {
	fun clone(): MoqTokioWebsocketConfig
	val enabledGet: kotlin.Boolean?
	val delayGet: moq.TokioDuration?
	fun resolve(): moq.MoqTokioWebsocketResolved
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioWebsocketConfigRefMut : MoqTokioWebsocketConfigRef {
	fun enabledSet(value: kotlin.Boolean?)
	fun delaySet(value: moq.TokioDuration?)
}
class BorrowedMoqTokioWebsocketConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioWebsocketConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioWebsocketConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioWebsocketConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioWebsocketConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioConnectionObservationRef {
	fun clone(): MoqTokioConnectionObservation
	@get:kotlin.jvm.JvmName("getRevisionGet") val revisionGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getConnectsGet") val connectsGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getLastConnectedGet") val lastConnectedGet: moq.ClockInstant?
	val phaseGet: moq.BorrowedMoqTokioConnectionPhase
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioConnectionObservationRefMut : MoqTokioConnectionObservationRef {
	@kotlin.jvm.JvmName("revisionSet") fun revisionSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("connectsSet") fun connectsSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("lastConnectedSet") fun lastConnectedSet(value: moq.ClockInstant?)
	fun phaseSet(value: moq.MoqTokioConnectionPhase)
}
class BorrowedMoqTokioConnectionObservation internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioConnectionObservationMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioConnectionObservation internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioConnectionObservationRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioConnectionSnapshotRef {
	val statsGet: moq.SessionStats
	val versionGet: moq.Version
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioConnectionSnapshotRefMut : MoqTokioConnectionSnapshotRef {
	fun statsSet(value: moq.SessionStats)
	fun versionSet(value: moq.Version)
}
class BorrowedMoqTokioConnectionSnapshot internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioConnectionSnapshotMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioConnectionSnapshot internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioConnectionSnapshotRefMut {
	override fun close()
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioListenResolvedRef {
	fun clone(): MoqTokioListenResolved
	val versionsGet: moq.BorrowedVersions
	val timeoutGet: rust2.std.Duration?
	val tlsGet: moq.BorrowedTokioTlsListen
	@get:kotlin.jvm.JvmName("getPreferredV4Get") val preferredV4Get: rust2.std.SocketAddrV4?
	val preferredV6Get: rust2.std.SocketAddrV6?
	val lbGet: moq.BorrowedMoqTokioListenLoadBalancer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioListenResolvedRefMut : MoqTokioListenResolvedRef {
	fun bindSet(value: moq.TokioListenBind?)
	fun versionsSet(value: moq.Versions)
	fun implementationSet(value: rust2.std.Str?)
	fun timeoutSet(value: rust2.std.Duration?)
	fun tlsSet(value: moq.TokioTlsListen)
	@kotlin.jvm.JvmName("preferredV4Set") fun preferredV4Set(value: rust2.std.SocketAddrV4?)
	fun preferredV6Set(value: rust2.std.SocketAddrV6?)
	fun lbSet(value: moq.MoqTokioListenLoadBalancer)
	fun resetSecretSet(value: rust2.std.PathBuf?)
}
class BorrowedMoqTokioListenResolved internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioListenResolvedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioListenResolved internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioListenResolvedRefMut {
	override fun close()
	fun debug(): kotlin.String
	val bindGet: moq.TokioListenBind?
	val implementationGet: rust2.std.Str?
	val resetSecretGet: rust2.std.PathBuf?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioTcpConfigRef {
	fun clone(): MoqTokioTcpConfig
	val bindGet: rust2.std.SocketAddr?
	val tlsGet: kotlin.Boolean?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioTcpConfigRefMut : MoqTokioTcpConfigRef {
	fun bindSet(value: rust2.std.SocketAddr?)
	fun tlsSet(value: kotlin.Boolean?)
}
class BorrowedMoqTokioTcpConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioTcpConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioTcpConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioTcpConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioTcpConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioUnixConfigRef {
	fun clone(): MoqTokioUnixConfig
	val allowGet: moq.BorrowedMoqTokioUnixAllow
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioUnixConfigRefMut : MoqTokioUnixConfigRef {
	fun bindSet(value: rust2.std.PathBuf?)
	fun allowSet(value: moq.MoqTokioUnixAllow)
}
class BorrowedMoqTokioUnixConfig internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioUnixConfigMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioUnixConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioUnixConfigRefMut {
	override fun close()
	fun debug(): kotlin.String
	val bindGet: rust2.std.PathBuf?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioUnixConfig
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioListenLoadBalancerRef {
	fun clone(): MoqTokioListenLoadBalancer
	@get:kotlin.jvm.JvmName("getNonceGet") val nonceGet: rust2.std.USize?
	val forwardGet: moq.BorrowedMoqTokioListenForward
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioListenLoadBalancerRefMut : MoqTokioListenLoadBalancerRef {
	fun idSet(value: moq.MoqTokioQuicServerId?)
	@kotlin.jvm.JvmName("nonceSet") fun nonceSet(value: rust2.std.USize?)
	fun forwardSet(value: moq.MoqTokioListenForward)
}
class BorrowedMoqTokioListenLoadBalancer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioListenLoadBalancerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioListenLoadBalancer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioListenLoadBalancerRefMut {
	override fun close()
	fun debug(): kotlin.String
	val idGet: moq.MoqTokioQuicServerId?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioListenLoadBalancer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioListenResetRef {
	fun clone(): MoqTokioListenReset
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioListenResetRefMut : MoqTokioListenResetRef {
	fun secretSet(value: rust2.std.PathBuf?)
}
class BorrowedMoqTokioListenReset internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioListenResetMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioListenReset internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioListenResetRefMut {
	override fun close()
	fun debug(): kotlin.String
	val secretGet: rust2.std.PathBuf?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioListenReset
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioQuicResolvedRef {
	fun clone(): MoqTokioQuicResolved
	@get:kotlin.jvm.JvmName("getMaxStreamsGet") val maxStreamsGet: kotlin.ULong
	val gsoGet: kotlin.Boolean?
	val idleTimeoutGet: rust2.std.Duration?
	val pingIntervalGet: rust2.std.Duration?
	val mtuDiscoveryGet: kotlin.Boolean
	val congestionControlGet: moq.MoqTokioQuicCongestionControl
	@get:kotlin.jvm.JvmName("getReceiveWindowGet") val receiveWindowGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getStreamReceiveWindowGet") val streamReceiveWindowGet: kotlin.ULong
	@get:kotlin.jvm.JvmName("getSendWindowGet") val sendWindowGet: kotlin.ULong
	fun limits(): moq.KuicLimits
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioQuicResolvedRefMut : MoqTokioQuicResolvedRef {
	@kotlin.jvm.JvmName("maxStreamsSet") fun maxStreamsSet(value: kotlin.ULong)
	fun gsoSet(value: kotlin.Boolean?)
	fun idleTimeoutSet(value: rust2.std.Duration?)
	fun pingIntervalSet(value: rust2.std.Duration?)
	fun mtuDiscoverySet(value: kotlin.Boolean)
	fun congestionControlSet(value: moq.MoqTokioQuicCongestionControl)
	@kotlin.jvm.JvmName("receiveWindowSet") fun receiveWindowSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("streamReceiveWindowSet") fun streamReceiveWindowSet(value: kotlin.ULong)
	@kotlin.jvm.JvmName("sendWindowSet") fun sendWindowSet(value: kotlin.ULong)
	fun qlogSet(value: rust2.std.PathBuf?)
	fun keylogSet(value: rust2.std.PathBuf?)
}
class BorrowedMoqTokioQuicResolved internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioQuicResolvedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioQuicResolved internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioQuicResolvedRefMut {
	override fun close()
	fun debug(): kotlin.String
	val qlogGet: rust2.std.PathBuf?
	val keylogGet: rust2.std.PathBuf?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioQuicResolved
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KuicSockAdmissionAdmissionRef {
	fun clone(): KuicSockAdmissionAdmission
	fun enter(): moq.KuicSockAdmissionAdmitted?
	fun drain()
	@kotlin.jvm.JvmName("close_-kotlin") suspend fun close_(): moq.ClockInstant
	@kotlin.jvm.JvmName("close_") suspend fun `close_-java`(): moq.ClockInstant?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KuicSockAdmissionAdmissionRefMut : KuicSockAdmissionAdmissionRef {}
class BorrowedKuicSockAdmissionAdmission internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedKuicSockAdmissionAdmissionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class KuicSockAdmissionAdmission internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, KuicSockAdmissionAdmissionRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.KuicSockAdmissionAdmission
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioWebsocketListenerRef {
	@kotlin.jvm.Throws(MoqTokioWebsocketErrorException::class) fun localAddr(): rust2.std.SocketAddr
	fun acceptHealth(): moq.MoqTokioAcceptHealth
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioWebsocketListenerRefMut : MoqTokioWebsocketListenerRef {}
class BorrowedMoqTokioWebsocketListener internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioWebsocketListenerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioWebsocketListener internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioWebsocketListenerRefMut {
	override fun close()
	@kotlin.jvm.Throws(MoqTokioWebsocketErrorException::class) fun withProtocols(protocols: kotlin.collections.List<rust2.std.Str>): moq.MoqTokioWebsocketListener
	fun withQuic(quic: moq.MoqTokioQuicResolvedRef): moq.MoqTokioWebsocketListener
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MoqTokioWebsocketErrorException::class) suspend fun bind(addr: rust2.std.SocketAddr): moq.MoqTokioWebsocketListener
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioQuicDemuxDemuxRef {
	fun clone(): MoqTokioQuicDemuxDemux
	fun counters(): moq.BorrowedKuicSockDemuxCounters
	fun webrtc(): moq.MoqTokioQuicDemuxWebRtc
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioQuicDemuxDemuxRefMut : MoqTokioQuicDemuxDemuxRef {}
class BorrowedMoqTokioQuicDemuxDemux internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioQuicDemuxDemuxMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioQuicDemuxDemux internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioQuicDemuxDemuxRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioQuicDemuxDemux
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioServerStreamsRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioServerStreamsRefMut : MoqTokioServerStreamsRef {}
class BorrowedMoqTokioServerStreams internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioServerStreamsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioServerStreams internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioServerStreamsRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioServerStreams
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioServerQuicLimitsRef {
	fun clone(): MoqTokioServerQuicLimits
	@kotlin.jvm.Throws(StringException::class) fun set(limits: moq.KuicLimits)
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioServerQuicLimitsRefMut : MoqTokioServerQuicLimitsRef {}
class BorrowedMoqTokioServerQuicLimits internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioServerQuicLimitsMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioServerQuicLimits internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioServerQuicLimitsRefMut {
	override fun close()
	fun debug(): kotlin.String
}
class KuicLimits internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.KuicLimits
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getMaxStreamsGet") val maxStreamsGet: rust2.std.NonZeroU64?
	@kotlin.jvm.JvmName("maxStreamsSet") fun maxStreamsSet(value: rust2.std.NonZeroU64?)
	@get:kotlin.jvm.JvmName("getReceiveWindowGet") val receiveWindowGet: rust2.std.NonZeroU64?
	@kotlin.jvm.JvmName("receiveWindowSet") fun receiveWindowSet(value: rust2.std.NonZeroU64?)
	@get:kotlin.jvm.JvmName("getStreamReceiveWindowGet") val streamReceiveWindowGet: rust2.std.NonZeroU64?
	@kotlin.jvm.JvmName("streamReceiveWindowSet") fun streamReceiveWindowSet(value: rust2.std.NonZeroU64?)
	@get:kotlin.jvm.JvmName("getSendWindowGet") val sendWindowGet: rust2.std.NonZeroU64?
	@kotlin.jvm.JvmName("sendWindowSet") fun sendWindowSet(value: rust2.std.NonZeroU64?)
	val receiveRateGet: moq.KuicRate?
	fun receiveRateSet(value: moq.KuicRate?)
	val sendRateGet: moq.KuicRate?
	fun sendRateSet(value: moq.KuicRate?)
	val pingIntervalGet: rust2.std.Duration?
	fun pingIntervalSet(value: rust2.std.Duration?)
	@kotlin.jvm.Throws(StringException::class) fun validate()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.KuicLimits
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioConnectAddrRef {
	fun clone(): MoqTokioConnectAddr
	fun url(): moq.BorrowedUrl
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioConnectAddrRefMut : MoqTokioConnectAddrRef {}
class BorrowedMoqTokioConnectAddr internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioConnectAddrMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioConnectAddr internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioConnectAddrRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun addresses(): kotlin.collections.List<rust2.std.SocketAddr>?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(url: moq.Url): moq.MoqTokioConnectAddr
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MoqTokioConnectErrorException::class) fun pinned(url: moq.Url, addrs: kotlin.collections.List<rust2.std.SocketAddr>): moq.MoqTokioConnectAddr
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsPkiTypesTrustAnchorRef {
	fun clone(): RustlsPkiTypesTrustAnchor
	val subjectGet: moq.BorrowedRustlsPkiTypesDer
	val subjectPublicKeyInfoGet: moq.BorrowedRustlsPkiTypesDer
	fun toOwned(): moq.RustlsPkiTypesTrustAnchor
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsPkiTypesTrustAnchorRefMut : RustlsPkiTypesTrustAnchorRef {
	fun subjectSet(value: moq.RustlsPkiTypesDer)
	fun subjectPublicKeyInfoSet(value: moq.RustlsPkiTypesDer)
	fun nameConstraintsSet(value: moq.RustlsPkiTypesDer?)
}
class BorrowedRustlsPkiTypesTrustAnchor internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedRustlsPkiTypesTrustAnchorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class RustlsPkiTypesTrustAnchor internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, RustlsPkiTypesTrustAnchorRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val nameConstraintsGet: moq.RustlsPkiTypesDer?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioConnectionPhaseRef {
	fun clone(): MoqTokioConnectionPhase
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioConnectionPhaseRefMut : MoqTokioConnectionPhaseRef {}
class BorrowedMoqTokioConnectionPhase internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioConnectionPhaseMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioConnectionPhase internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioConnectionPhaseRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioQuicServerIdRef {
	fun clone(): MoqTokioQuicServerId
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioQuicServerIdRefMut : MoqTokioQuicServerIdRef {}
class BorrowedMoqTokioQuicServerId internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioQuicServerIdMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioQuicServerId internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioQuicServerIdRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioListenForwardRef {
	fun clone(): MoqTokioListenForward
	val bindGet: rust2.std.SocketAddr?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioListenForwardRefMut : MoqTokioListenForwardRef {
	fun bindSet(value: rust2.std.SocketAddr?)
	fun keySet(value: rust2.std.PathBuf?)
	fun peersSet(value: rust2.std.PathBuf?)
}
class BorrowedMoqTokioListenForward internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioListenForwardMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioListenForward internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioListenForwardRefMut {
	override fun close()
	fun debug(): kotlin.String
	val keyGet: rust2.std.PathBuf?
	val peersGet: rust2.std.PathBuf?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioListenForward
	}
}
class RustlsClientDangerDangerousClientConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	val cfgGet: moq.RustlsClientConfig
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsClientResumptionRef {
	fun clone(): RustlsClientResumption
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsClientResumptionRefMut : RustlsClientResumptionRef {}
class BorrowedRustlsClientResumption internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedRustlsClientResumptionMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class RustlsClientResumption internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, RustlsClientResumptionRefMut {
	override fun close()
	fun debug(): kotlin.String
	fun tls12Resumption(tls12: moq.RustlsClientTls12Resumption): moq.RustlsClientResumption
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.RustlsClientResumption
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("inMemorySessions-kotlin") fun inMemorySessions(num: rust2.std.USize): moq.RustlsClientResumption
		@kotlin.jvm.JvmStatic fun disabled(): moq.RustlsClientResumption
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsDistinguishedNameRef {
	fun clone(): RustlsDistinguishedName
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsDistinguishedNameRefMut : RustlsDistinguishedNameRef {}
class BorrowedRustlsDistinguishedName internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedRustlsDistinguishedNameMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class RustlsDistinguishedName internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, RustlsDistinguishedNameRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic fun inSequence(bytes: rust2.std.Bytes): moq.RustlsDistinguishedName
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioWebsocketResolvedRef {
	fun clone(): MoqTokioWebsocketResolved
	val enabledGet: kotlin.Boolean
	val delayGet: rust2.std.Duration
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioWebsocketResolvedRefMut : MoqTokioWebsocketResolvedRef {
	fun enabledSet(value: kotlin.Boolean)
	fun delaySet(value: rust2.std.Duration)
}
class BorrowedMoqTokioWebsocketResolved internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioWebsocketResolvedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioWebsocketResolved internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioWebsocketResolvedRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioUnixAllowRef {
	fun clone(): MoqTokioUnixAllow
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioUnixAllowRefMut : MoqTokioUnixAllowRef {
	@kotlin.jvm.JvmName("uidSet") fun uidSet(value: kotlin.UIntArray)
	@kotlin.jvm.JvmName("gidSet") fun gidSet(value: kotlin.UIntArray)
	fun pidSet(value: kotlin.IntArray)
}
class BorrowedMoqTokioUnixAllow internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioUnixAllowMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioUnixAllow internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioUnixAllowRefMut {
	override fun close()
	fun debug(): kotlin.String
	@get:kotlin.jvm.JvmName("getUidGet") val uidGet: kotlin.UIntArray
	@get:kotlin.jvm.JvmName("getGidGet") val gidGet: kotlin.UIntArray
	val pidGet: kotlin.IntArray
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioUnixAllow
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KuicSockAdmissionAdmittedRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KuicSockAdmissionAdmittedRefMut : KuicSockAdmissionAdmittedRef {}
class BorrowedKuicSockAdmissionAdmitted internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedKuicSockAdmissionAdmittedMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class KuicSockAdmissionAdmitted internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, KuicSockAdmissionAdmittedRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioWebsocketErrorRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioWebsocketErrorRefMut : MoqTokioWebsocketErrorRef {}
class BorrowedMoqTokioWebsocketError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioWebsocketErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioWebsocketError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioWebsocketErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KuicSockDemuxCountersRef {
	fun clone(): KuicSockDemuxCounters
	fun discard(reason: moq.KuicSockDemuxDiscard)
	@kotlin.jvm.JvmName("get") fun get(reason: moq.KuicSockDemuxDiscard): kotlin.ULong
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KuicSockDemuxCountersRefMut : KuicSockDemuxCountersRef {}
class BorrowedKuicSockDemuxCounters internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedKuicSockDemuxCountersMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class KuicSockDemuxCounters internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, KuicSockDemuxCountersRefMut {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.KuicSockDemuxCounters
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioQuicDemuxWebRtcRef {
	suspend fun recv(): moq.MoqTokioQuicDemuxDatagram?
	fun pin(remote: rust2.std.SocketAddr): moq.KuicSockDemuxPin
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioQuicDemuxWebRtcRefMut : MoqTokioQuicDemuxWebRtcRef {}
class BorrowedMoqTokioQuicDemuxWebRtc internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioQuicDemuxWebRtcMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioQuicDemuxWebRtc internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioQuicDemuxWebRtcRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsPkiTypesDerRef {
	fun clone(): RustlsPkiTypesDer
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface RustlsPkiTypesDerRefMut : RustlsPkiTypesDerRef {}
class BorrowedRustlsPkiTypesDer internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedRustlsPkiTypesDerMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class RustlsPkiTypesDer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, RustlsPkiTypesDerRefMut {
	override fun close()
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic fun fromSlice(der: rust2.std.StaticBytes): moq.RustlsPkiTypesDer
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioQuicDemuxDatagramRef {
	fun clone(): MoqTokioQuicDemuxDatagram
	val remoteGet: rust2.std.SocketAddr
	val localGet: rust2.std.IpAddr?
	val dataGet: BorrowedBytes
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface MoqTokioQuicDemuxDatagramRefMut : MoqTokioQuicDemuxDatagramRef {
	fun remoteSet(value: rust2.std.SocketAddr)
	fun localSet(value: rust2.std.IpAddr?)
	fun dataSet(value: rust2.std.Bytes)
}
class BorrowedMoqTokioQuicDemuxDatagram internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedMoqTokioQuicDemuxDatagramMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class MoqTokioQuicDemuxDatagram internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, MoqTokioQuicDemuxDatagramRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KuicSockDemuxPinRef {}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface KuicSockDemuxPinRefMut : KuicSockDemuxPinRef {}
class BorrowedKuicSockDemuxPin internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedKuicSockDemuxPinMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class KuicSockDemuxPin internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, KuicSockDemuxPinRefMut {
	override fun close()
	fun debug(): kotlin.String
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface UrlRef {
	fun clone(): Url
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface UrlRefMut : UrlRef {}
class BorrowedUrl internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : Ref<Url>(ptr, len, node, epoch), UrlRef {
	override fun toString(): kotlin.String
}
class BorrowedUrlMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) : RefMut<Url>(ptr, len, node, epoch), UrlRefMut {
	override fun toString(): kotlin.String
}
class Url internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, UrlRefMut, kotlin.Comparable<Url> {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.Url): kotlin.Int?
	override fun compareTo(other: moq.Url): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(StringException::class) fun parse(input: rust2.std.Str): moq.Url
	}
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface JsonRef {
	fun toText(): rust2.std.Str
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface JsonRefMut : JsonRef {}
class BorrowedJson internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedJsonMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class Json internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, JsonRefMut {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(StringException::class) fun parse(input: rust2.std.Str): moq.Json
	}
}
class Instant internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, kotlin.Comparable<Instant> {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.Instant
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.Instant): kotlin.Int?
	override fun compareTo(other: moq.Instant): kotlin.Int
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface IoErrorRef {
	fun kind(): moq.IoErrorKind
	fun rawOsError(): kotlin.Int?
}
@kotlin.Suppress("INAPPLICABLE_JVM_NAME") sealed interface IoErrorRefMut : IoErrorRef {}
class BorrowedIoError internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class BorrowedIoErrorMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long)
class IoError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, IoErrorRefMut {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
class RustlsServerConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.RustlsServerConfig
}
class RustlsResolvesClientCert internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.RustlsResolvesClientCert
}
class RustlsKeyLog internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.RustlsKeyLog
}
class RustlsTimeProvider internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.RustlsTimeProvider
}
class RustlsCertDecompressor internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
}
class RustlsCertCompressor internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
}
class RustlsCompressionCache internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.RustlsCompressionCache
}
class RustlsCryptoProvider internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.RustlsCryptoProvider
}
interface TransportMetrics {}
class ClockElapsedException(@get:kotlin.jvm.JvmName("getError-kotlin") val error: moq.ClockElapsed) : Exception() {
	override val message: String
	companion object {}
}
class DecodeErrorException(val error: moq.DecodeError) : Exception() {
	override val message: String
}
class EncodeErrorException(val error: moq.EncodeError) : Exception() {
	override val message: String
}
class ErrorException(val error: moq.Error) : Exception() {
	override val message: String
}
class HangErrorException(val error: moq.HangError) : Exception() {
	override val message: String
}
class InvalidPrefixException(val error: moq.InvalidPrefix) : Exception() {
	override val message: String
}
class IoErrorException(val error: moq.IoError) : Exception() {
	override val message: String
}
class MoqTokioConnectErrorException(val error: moq.MoqTokioConnectError) : Exception() {
	override val message: String
}
class MoqTokioWebsocketErrorException(val error: moq.MoqTokioWebsocketError) : Exception() {
	override val message: String
}
class MuxCodecAacAdtsErrorException(val error: moq.MuxCodecAacAdtsError) : Exception() {
	override val message: String
}
class MuxCodecAacErrorException(val error: moq.MuxCodecAacError) : Exception() {
	override val message: String
}
class MuxCodecAnnexbErrorException(val error: moq.MuxCodecAnnexbError) : Exception() {
	override val message: String
}
class MuxCodecFlacErrorException(val error: moq.MuxCodecFlacError) : Exception() {
	override val message: String
}
class MuxCodecH264ErrorException(val error: moq.MuxCodecH264Error) : Exception() {
	override val message: String
}
class MuxCodecH265ErrorException(val error: moq.MuxCodecH265Error) : Exception() {
	override val message: String
}
class MuxCodecMp3ErrorException(val error: moq.MuxCodecMp3Error) : Exception() {
	override val message: String
}
class MuxCodecOpusErrorException(val error: moq.MuxCodecOpusError) : Exception() {
	override val message: String
}
class MuxContainerFmp4ErrorException(val error: moq.MuxContainerFmp4Error) : Exception() {
	override val message: String
}
class MuxContainerTsErrorException(val error: moq.MuxContainerTsError) : Exception() {
	override val message: String
}
class MuxErrorException(val error: moq.MuxError) : Exception() {
	override val message: String
}
class PathErrorException(val error: moq.PathError) : Exception() {
	override val message: String
}
class StringException(val error: rust2.std.Str) : Exception() {
	override val message: String
}
class TimeOverflowException(@get:kotlin.jvm.JvmName("getError-kotlin") val error: moq.TimeOverflow) : Exception() {
	override val message: String
	companion object {}
}
class TokioErrorException(val error: moq.TokioError) : Exception() {
	override val message: String
}
class TokioTlsErrorException(val error: moq.TokioTlsError) : Exception() {
	override val message: String
}
val PATH_MAX_PARTS: rust2.std.USize @kotlin.jvm.JvmName("getPATH_MAX_PARTS-kotlin")
val PATH_MAX_BYTES: rust2.std.USize @kotlin.jvm.JvmName("getPATH_MAX_BYTES-kotlin")
const val SETUP_TOKEN_OUT_OF_BAND: ULong
const val TRANSPORT_MIN_RECEIVE_WINDOW: ULong
const val TRANSPORT_SETUP_RECEIVE_WINDOW: ULong
const val HANG_CATALOG_MAX_SAFE_INTEGER: ULong
val IMPLEMENTATION: rust2.std.Str
val ALPNS: kotlin.collections.List<rust2.std.Str>
@kotlin.jvm.JvmName("clockNow-kotlin") fun clockNow(): moq.ClockInstant
@kotlin.jvm.JvmName("clockWall-kotlin") fun clockWall(): moq.ClockWall
fun clockOrigin(): kotlin.Pair<moq.ClockInstant, moq.ClockWall>
fun clockRng(): moq.ClockRng
fun clockSeed(): kotlin.ULong
fun clockHostTime()
suspend fun clockDrive(poll: (moq.ClockInstant, moq.Waiter) -> moq.ClockInstant?): rust2.std.Str
fun clockInterval(period: rust2.std.Duration): moq.ClockInterval
@kotlin.jvm.JvmName("clockIntervalAt-kotlin") fun clockIntervalAt(start: moq.ClockInstant, period: rust2.std.Duration): moq.ClockInterval
suspend fun clockSleep(duration: rust2.std.Duration)
@kotlin.jvm.JvmName("clockSleepUntil-kotlin") suspend fun clockSleepUntil(at: moq.ClockInstant)
@kotlin.jvm.Throws(ClockElapsedException::class) suspend fun <T> clockTimeout(duration: rust2.std.Duration, future: suspend () -> T): T
@kotlin.jvm.JvmName("clockTimeoutAt-kotlin") @kotlin.jvm.Throws(ClockElapsedException::class) suspend fun <T> clockTimeoutAt(deadline: moq.ClockInstant, future: suspend () -> T): T
fun pathEscape(content: rust2.std.Str): rust2.std.Str
fun pathUnescape(segment: rust2.std.Str): rust2.std.Str
val SERVERDEFAULTTIMEOUT: rust2.std.Duration
@kotlin.jvm.Throws(DecodeErrorException::class) fun varintDecodeQuic(r: rust2.std.Mut<rust2.std.Bytes>): kotlin.ULong
@kotlin.jvm.JvmName("varintEncodeQuic") @kotlin.jvm.Throws(EncodeErrorException::class) fun varintEncodeQuic(value: kotlin.ULong, w: rust2.std.Mut<rust2.std.Bytes>)
val CACHEDEFAULTEXPIRY: rust2.std.Duration
val HANGECHOSUFFIX: rust2.std.Str
val HANGECHOTRACK: rust2.std.Str
fun hangEchoIsEcho(path: moq.PathRef): kotlin.Boolean
@get:kotlin.jvm.JvmName("getHANGCATALOGPRIORITY-kotlin") val HANGCATALOGPRIORITY: moq.HangCatalogPriorities
val HANGCONTAINERMAXAGE: rust2.std.Duration
@get:kotlin.jvm.JvmName("getHANGCONTAINERTIMESCALE-kotlin") val HANGCONTAINERTIMESCALE: moq.Timescale
fun hangContainerTrackInfo(priority: kotlin.Byte): moq.TrackInfo
val MUXCONTAINERDELAYMAX: rust2.std.Duration
val MUXRATERETRY: rust2.std.Duration
@kotlin.jvm.Throws(TokioTlsErrorException::class) fun tokioTlsParseFingerprint(value: rust2.std.Str): ArrayU8x32
fun tokioOriginSpawn(): moq.OriginProducer
fun transportMemoryPair(config: moq.TransportMemoryConfig): kotlin.Pair<moq.TransportMemorySession, moq.TransportMemorySession>
@kotlin.jvm.Throws(MuxErrorException::class) fun muxCodecAacConfig(init: rust2.std.Bytes): moq.HangCatalogAudioConfig
val MUXCODECANNEXBSTARTCODE: rust2.std.Bytes
@kotlin.jvm.JvmName("muxCodecAnnexbFromLengthPrefixed-kotlin") @kotlin.jvm.Throws(MuxCodecAnnexbErrorException::class) fun muxCodecAnnexbFromLengthPrefixed(payload: rust2.std.Bytes, lengthSize: rust2.std.USize, prefix: rust2.std.Bytes?): rust2.std.Bytes
fun muxCodecAnnexbBuildPrefix(nals: kotlin.collections.List<rust2.std.Bytes>): rust2.std.Bytes
@kotlin.jvm.JvmName("muxCodecAnnexbLengthPrefixedToAnnexb-kotlin") @kotlin.jvm.Throws(MuxCodecAnnexbErrorException::class) fun muxCodecAnnexbLengthPrefixedToAnnexb(data: rust2.std.Bytes, lengthSize: rust2.std.USize, out: rust2.std.Mut<rust2.std.Bytes>)
@kotlin.jvm.Throws(MuxCodecAnnexbErrorException::class) fun muxCodecAnnexbAfterStartCode(b: rust2.std.Bytes): rust2.std.USize?
fun muxCodecAnnexbFindStartCode(b: rust2.std.Bytes): kotlin.Pair<rust2.std.USize, rust2.std.USize>?
@kotlin.jvm.Throws(MuxErrorException::class) fun muxCodecFlacConfig(init: rust2.std.Bytes): moq.HangCatalogAudioConfig
@kotlin.jvm.Throws(MuxErrorException::class) fun muxCodecH264Config(buf: rust2.std.Bytes): moq.HangCatalogVideoConfig
@kotlin.jvm.Throws(MuxErrorException::class) fun muxCodecH265Config(buf: rust2.std.Bytes): moq.HangCatalogVideoConfig
@kotlin.jvm.Throws(MuxErrorException::class) fun muxCodecMp3Config(init: rust2.std.Bytes): moq.HangCatalogAudioConfig
val MUXCODECOPUSWARMUP: rust2.std.Duration
fun muxCodecOpusPacketSamples(packet: rust2.std.Bytes): kotlin.UInt?
@kotlin.jvm.Throws(MuxErrorException::class) fun muxCodecOpusConfig(init: rust2.std.Bytes): moq.HangCatalogAudioConfig
@kotlin.jvm.Throws(MuxErrorException::class) fun muxContainerMp4Repair(file: java.nio.channels.SeekableByteChannel, chapters: kotlin.collections.List<moq.MuxContainerMp4Chapter>): moq.MuxContainerMp4Finish?
interface StartSeekable {
	fun seekStart(offset: ULong): ULong
	interface Java {
		@kotlin.jvm.Throws(java.io.IOException::class) fun seekStart(offset: Long): Long
	}
}

// rust2/std/FastNative.kt
package dalvik.annotation.optimization
@Retention(AnnotationRetention.BINARY) @Target(AnnotationTarget.FUNCTION) annotation class FastNative

// rust2/std/std.kt
@kotlin.jvm.JvmField val ABI: Int
@kotlin.RequiresOptIn("only rust2's generated bindings use this, which changes with rust2-std's ABI", kotlin.RequiresOptIn.Level.ERROR) @kotlin.annotation.Retention(kotlin.annotation.AnnotationRetention.BINARY) @kotlin.annotation.Target(kotlin.annotation.AnnotationTarget.CLASS, kotlin.annotation.AnnotationTarget.FUNCTION, kotlin.annotation.AnnotationTarget.PROPERTY)
annotation class RuntimeApi
fun interface Waker {
	fun wake()
}
class Mut<T>(var value: T)
class Bytes private constructor(private val array: ByteArray?, private val direct: java.nio.ByteBuffer?, private val lent: Lent?, private val offset: Int, val size: Int) {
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
class Str private constructor(bytes: ByteArray, given: Boolean) : kotlin.Comparable<Str> {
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
