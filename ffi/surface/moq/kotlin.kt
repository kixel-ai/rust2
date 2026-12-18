// moq.kt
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
	fun update(current: moq.TrackSubscription, subscription: moq.TrackSubscription): moq.TrackSubscription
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
	fun asStr(): rust2.std.Str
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
	fun asStr(): rust2.std.Str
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
	fun asStr(): rust2.std.Str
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
	fun asStr(): rust2.std.Str
	companion object {}
}
enum class StatsFailure(internal val value: Int) {
	IDLE_TIMEOUT(0),
	TRANSPORT(1),
	APPLICATION(2),
	EXPIRED(3);
	fun debug(): kotlin.String
	fun asStr(): rust2.std.Str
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
	fun asStr(): rust2.std.Str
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
	fun asStr(): rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<moq.StatsRouteClose>
	}
}
enum class StatsRouteRefusal(internal val value: Int) {
	PATH(0),
	SCOPE(1),
	LOOPED(2);
	fun debug(): kotlin.String
	fun asStr(): rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<moq.StatsRouteRefusal>
	}
}
enum class StatsWithdrawal(internal val value: Int) {
	DEAD(0),
	DRAIN(1);
	fun debug(): kotlin.String
	fun asStr(): rust2.std.Str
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
	fun extension(): rust2.std.Str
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
	fun trackSuffix(): rust2.std.Str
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
	fun name_(): rust2.std.Str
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
	fun trackSuffix(): rust2.std.Str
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
	fun asStr(): rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<moq.MoqTokioAcceptFailure>
		@kotlin.jvm.JvmStatic fun classify(err: moq.IoError): moq.MoqTokioAcceptFailure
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
	fun asStr(): rust2.std.Str?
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
	fun asStr(): rust2.std.Str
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
class Park internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.Park
	fun hold(cx: rust2.std.Waker): moq.Waiter
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Park
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(waiter: moq.Waiter): moq.Park
	}
}
class Waiter internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.Waiter
	fun isNoop(): kotlin.Boolean
	fun register(list: moq.WaiterList)
	fun waker(): rust2.std.Waker
	fun context(): rust2.std.Waker
	fun batch(poll: () -> rust2.std.Str): rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(waker: rust2.std.Waker): moq.Waiter
		@kotlin.jvm.JvmStatic fun noop(): moq.Waiter
		@kotlin.jvm.JvmStatic suspend fun pollFuture(future: suspend () -> kotlin.Unit)
	}
}
class WaiterList internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun register(waiter: moq.Waiter)
	fun take(): moq.WaiterList
	fun isEmpty(): kotlin.Boolean
	fun wake()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.WaiterList
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.WaiterList
	}
}
class DecodeError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.DecodeError
}
class Driver internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("poll-kotlin") @kotlin.jvm.Throws(ErrorException::class) fun poll(now: moq.ClockInstant, waiter: moq.Waiter): moq.ClockInstant?
}
class Identity internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, kotlin.Comparable<Identity> {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.Identity
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.Identity): kotlin.Int?
	override fun compareTo(other: moq.Identity): kotlin.Int
	fun asStr(): rust2.std.Str
	fun isMinted(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic fun random(): moq.Identity
	}
}
class Path internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, kotlin.Comparable<Path> {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.Path
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.Path): kotlin.Int?
	override fun compareTo(other: moq.Path): kotlin.Int
	fun hasPrefix(prefix: moq.Path): kotlin.Boolean
	fun stripPrefix(prefix: moq.Path): moq.Path?
	@kotlin.jvm.JvmName("head-kotlin") fun head(n: rust2.std.USize): moq.Path?
	fun asStr(): rust2.std.Str
	fun isEmpty(): kotlin.Boolean
	@kotlin.jvm.JvmName("len-kotlin") fun len(): rust2.std.USize
	@kotlin.jvm.Throws(PathErrorException::class) fun join(other: moq.Path): moq.Path
	@kotlin.jvm.Throws(PathErrorException::class) fun resolve(rel: moq.PathRelative): moq.Path
	fun tryResolve(rel: moq.PathRelative): moq.Path?
	fun relative(base: moq.Path): moq.PathRelative?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Path
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(PathErrorException::class) fun new(s: rust2.std.Str): moq.Path
		@kotlin.jvm.JvmStatic fun fromStatic(s: rust2.std.StaticStr): moq.Path
		@kotlin.jvm.JvmStatic fun empty(): moq.Path
	}
}
class Prefix internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, kotlin.Comparable<Prefix> {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.Prefix
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.Prefix): kotlin.Int?
	override fun compareTo(other: moq.Prefix): kotlin.Int
	fun asStr(): rust2.std.Str
	fun isEmpty(): kotlin.Boolean
	fun matches(path: rust2.std.Str): kotlin.Boolean
	fun overlaps(path: rust2.std.Str): kotlin.Boolean
	@kotlin.jvm.Throws(InvalidPrefixException::class) fun rooted(root: rust2.std.Str): moq.Prefix
	fun rebase(root: rust2.std.Str): moq.Prefix?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Prefix
		@kotlin.jvm.JvmStatic fun all(): moq.Prefix
	}
}
class Prefixes internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.Prefixes
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun insert(prefix: moq.Prefix): kotlin.Boolean
	fun matches(path: rust2.std.Str): kotlin.Boolean
	fun covers(other: moq.Prefixes): kotlin.Boolean
	fun overlaps(path: rust2.std.Str): kotlin.Boolean
	fun intersect(other: moq.Prefixes): moq.Prefixes
	fun rebase(root: rust2.std.Str): moq.Prefixes
	@kotlin.jvm.Throws(InvalidPrefixException::class) fun rooted(root: rust2.std.Str): moq.Prefixes
	fun iter(): kotlin.collections.List<moq.Prefix>
	@kotlin.jvm.JvmName("len-kotlin") fun len(): rust2.std.USize
	fun isEmpty(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Prefixes
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.Prefixes
		@kotlin.jvm.JvmStatic fun all(): moq.Prefixes
	}
}
class Server internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.Server
	fun withPublisherProducer(publish: moq.OriginProducer): moq.Server
	fun withPublisherConsumer(publish: moq.OriginConsumer): moq.Server
	fun withSubscriber(subscribe: moq.OriginProducer): moq.Server
	fun withAllocator(allocator: moq.BandwidthAllocator): moq.Server
	fun withStats(stats: moq.StatsSession): moq.Server
	fun withLimits(limits: moq.SessionLimits): moq.Server
	fun withVersions(versions: moq.Versions): moq.Server
	fun withImplementation(implementation: rust2.std.Str): moq.Server
	fun withTimeout(timeout: rust2.std.Duration?): moq.Server
	@kotlin.jvm.JvmName("deadline-kotlin") fun deadline(arrived: moq.ClockInstant): moq.ClockInstant?
	@kotlin.jvm.JvmName("withReceiveWindow-kotlin") fun withReceiveWindow(window: rust2.std.NonZeroU64): moq.Server
	@kotlin.jvm.JvmName("withCost-kotlin") fun withCost(cost: moq.OriginCost): moq.Server
	@kotlin.jvm.JvmName("acceptSession-kotlin") @kotlin.jvm.Throws(ErrorException::class) suspend fun acceptSession(now: moq.ClockInstant, session: moq.TransportMemorySession): kotlin.Pair<moq.Session, moq.Driver>
	@kotlin.jvm.JvmName("handshakeSession-kotlin") @kotlin.jvm.Throws(ErrorException::class) suspend fun handshakeSession(now: moq.ClockInstant, session: moq.TransportMemorySession): moq.ServerHandshake
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Server
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.Server
	}
}
class Session internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.Session
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun version(): moq.Version
	suspend fun peerImplementation(): rust2.std.Str?
	fun sendBandwidth(): moq.BandwidthConsumer?
	fun allocator(): moq.BandwidthAllocator
	fun recvBandwidth(): moq.BandwidthConsumer?
	fun viewers(): moq.BandwidthViewers
	fun stats(): moq.SessionStats
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(ErrorException::class) suspend fun close_()
	suspend fun closed(): moq.Error
	@kotlin.jvm.Throws(ErrorException::class) fun goaway(goaway: moq.GoawayGoaway)
	fun draining(): moq.GoawayConsumer
	suspend fun idle()
	fun liveness(): moq.TransportLiveness?
	suspend fun livenessChanged(last: moq.TransportLiveness): moq.TransportLiveness?
	fun auth(): moq.AuthHandle
}
class Client internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.Client
	fun withPublisherProducer(publish: moq.OriginProducer): moq.Client
	fun withPublisherConsumer(publish: moq.OriginConsumer): moq.Client
	fun withSubscriber(subscribe: moq.OriginProducer): moq.Client
	fun withStats(stats: moq.StatsSession): moq.Client
	fun withLimits(limits: moq.SessionLimits): moq.Client
	fun withAllocator(allocator: moq.BandwidthAllocator): moq.Client
	fun withViewers(viewers: moq.BandwidthViewers): moq.Client
	fun withVersions(versions: moq.Versions): moq.Client
	fun withUrl(url: moq.Url): moq.Client
	fun url(): moq.Url?
	fun withToken(token: moq.SetupToken): moq.Client
	fun withAuth(auth: moq.AuthHandle): moq.Client
	fun withImplementation(implementation: rust2.std.Str): moq.Client
	@kotlin.jvm.JvmName("withCost-kotlin") fun withCost(cost: moq.OriginCost): moq.Client
	@kotlin.jvm.JvmName("withPeerNode-kotlin") fun withPeerNode(node: rust2.std.NonZeroU64): moq.Client
	@kotlin.jvm.JvmName("connectSession-kotlin") @kotlin.jvm.Throws(ErrorException::class) suspend fun connectSession(now: moq.ClockInstant, session: moq.TransportMemorySession): kotlin.Pair<moq.Session, moq.Driver>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Client
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.Client
	}
}
class Error internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.Error
	fun session(): moq.SessionError?
	fun stream(): moq.StreamError?
	fun retry(): moq.Retry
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
	fun asStr(): rust2.std.Str
	fun alpn(): rust2.std.Str
	fun isLite(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic val ALL: kotlin.collections.List<moq.Version>
	}
}
class Versions internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.Versions
	fun alpns(): kotlin.collections.List<rust2.std.Str>
	fun filter(other: moq.Versions): moq.Versions?
	fun select(version: moq.Version): moq.Version?
	fun contains(version: moq.Version): kotlin.Boolean
	fun iter(): kotlin.collections.List<moq.Version>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.Versions
	}
}
class ClockClock internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.ClockClock
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@kotlin.jvm.JvmName("now-kotlin") fun now(): moq.ClockInstant
	@kotlin.jvm.JvmName("wall-kotlin") fun wall(): moq.ClockWall
	fun suspended(): rust2.std.Duration
	companion object {
		@kotlin.jvm.JvmStatic fun current(): moq.ClockClock
	}
}
class ClockDeadline internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("set") fun set(at: moq.ClockInstant?)
	@kotlin.jvm.JvmName("deadline") fun deadline(): moq.ClockInstant?
	suspend fun poll()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(deadlines: moq.ClockDeadlines): moq.ClockDeadline
		@kotlin.jvm.JvmStatic fun after(deadlines: moq.ClockDeadlines, duration: rust2.std.Duration): moq.ClockDeadline
	}
}
class ClockDeadlines internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.ClockDeadlines
	@kotlin.jvm.JvmName("advance-kotlin") fun advance(now: moq.ClockInstant)
	@kotlin.jvm.JvmName("park") fun park(waiter: moq.Waiter): moq.ClockInstant?
	@kotlin.jvm.JvmName("next") fun next(): moq.ClockInstant?
	@kotlin.jvm.JvmName("now-kotlin") fun now(): moq.ClockInstant
	fun enter(): moq.ClockEntered
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") fun new(now: moq.ClockInstant): moq.ClockDeadlines
	}
}
class ClockEntered internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
}
class ClockManual internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.ClockManual
	@kotlin.jvm.JvmName("now-kotlin") fun now(): moq.ClockInstant
	@kotlin.jvm.JvmName("wall-kotlin") fun wall(): moq.ClockWall
	fun suspended(): rust2.std.Duration
	fun advance(duration: rust2.std.Duration)
	@kotlin.jvm.JvmName("stepWall-kotlin") fun stepWall(wall: moq.ClockWall)
	fun setDrift(ppm: kotlin.Int)
	fun suspend(duration: rust2.std.Duration)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.ClockManual
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getWALLSTART-kotlin") val WALLSTART: moq.ClockWall
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.ClockManual
	}
}
class ClockRng internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
}
class ClockInterval internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("tick-kotlin") suspend fun tick(): moq.ClockInstant
	fun setMissedTickBehavior(missed: moq.ClockMissedTickBehavior)
	fun period(): rust2.std.Duration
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
class CoopBudget internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.CoopBudget
	suspend fun pollYield()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(passes: kotlin.UInt): moq.CoopBudget
	}
}
class HangCatalog internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalog
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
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
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalog
		@kotlin.jvm.JvmStatic val DEFAULTNAME: rust2.std.Str
		@kotlin.jvm.JvmStatic fun defaultTrackInfo(): moq.TrackInfo
		@kotlin.jvm.JvmStatic fun defaultSubscription(): moq.TrackSubscription
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun fromSlice(v: rust2.std.Bytes): moq.HangCatalog
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun fromReader(reader: rust2.std.Bytes): moq.HangCatalog
	}
}
class HangCatalog_Extra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalog_Extra
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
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
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalog_Extra
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun fromSlice(v: rust2.std.Bytes): moq.HangCatalog_Extra
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun fromReader(reader: rust2.std.Bytes): moq.HangCatalog_Extra
	}
}
class HangCatalogExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogExt
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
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
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogExt
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun fromSlice(v: rust2.std.Bytes): moq.HangCatalogExt
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(HangErrorException::class) fun fromReader(reader: rust2.std.Bytes): moq.HangCatalogExt
	}
}
class HangError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.HangError
}
class MuxClock internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxClock
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun now(): moq.Timestamp
	@kotlin.jvm.JvmName("capture-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun capture(at: moq.ClockInstant): moq.Timestamp
	@kotlin.jvm.JvmName("timescale-kotlin") fun timescale(): moq.Timescale
	fun wall(): moq.HangCatalogClock?
	@kotlin.jvm.JvmName("wallClock-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun wallClock(pts: moq.Timestamp): moq.ClockWall
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxClock
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getTIMESCALE-kotlin") val TIMESCALE: moq.Timescale
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.MuxClock
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("at-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun at(epoch: moq.ClockInstant, wall: moq.ClockWall): moq.MuxClock
	}
}
class MuxIngest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxIngest
	val maxAgeGet: rust2.std.Duration?
	fun maxAgeSet(value: rust2.std.Duration?)
	val bandwidthGet: moq.BandwidthAllocator
	fun bandwidthSet(value: moq.BandwidthAllocator)
	val lingerGet: rust2.std.Duration
	fun lingerSet(value: rust2.std.Duration)
	val rateGet: moq.BandwidthLimit?
	fun rateSet(value: moq.BandwidthLimit?)
	fun catalog(): moq.MuxCatalogConfig
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxIngest
	}
}
class MuxLingerUnit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	suspend fun wait()
	companion object {
		@kotlin.jvm.JvmStatic val DEFAULT: rust2.std.Duration
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcasts: kotlin.collections.List<moq.BroadcastProducer>, duration: rust2.std.Duration): moq.MuxLingerUnit
	}
}
class MuxPacer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun withLead(lead: rust2.std.Duration): moq.MuxPacer
	fun withDelay(delay: rust2.std.Duration): moq.MuxPacer
	@kotlin.jvm.JvmName("pace-kotlin") fun pace(ts: moq.Timestamp, now: moq.ClockInstant): moq.ClockInstant
	@kotlin.jvm.JvmName("due") fun due(ts: moq.Timestamp): moq.ClockInstant?
	fun slack(): rust2.std.Duration
	@kotlin.jvm.JvmName("hurry-kotlin") fun hurry(ts: moq.Timestamp, now: moq.ClockInstant): moq.ClockInstant
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxPacer
	}
}
class MuxBinding internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun broadcast(): moq.BroadcastConsumer
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastConsumer): moq.MuxBinding
	}
}
class MuxSource internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxSource
	fun stats(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangEchoRendition>>
	fun broadcast(): moq.BroadcastConsumer
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun catalogExtra(format: moq.MuxCatalogCatalogFormat): moq.MuxCatalogConsumerExtra
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun catalogExt(format: moq.MuxCatalogCatalogFormat): moq.MuxCatalogConsumerExt
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun catalogUnit(format: moq.MuxCatalogCatalogFormat): moq.MuxCatalogConsumer
	fun resolveReference(rel: moq.PathRelative?): moq.Path?
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun resolve(rel: moq.PathRelative?): moq.BroadcastConsumer
	@kotlin.jvm.Throws(MuxErrorException::class) fun bind(rel: moq.PathRelative?): moq.MuxBinding
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun subscribeTrack(rel: moq.PathRelative?, name: rust2.std.Str): moq.TrackSubscriber
	@kotlin.jvm.Throws(MuxErrorException::class) fun follow(rel: moq.PathRelative?): moq.MuxFollowIdentities
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(origin: moq.OriginConsumer, broadcast: moq.BroadcastConsumer): moq.MuxSource
	}
}
class MuxError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.MuxError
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
class TokioBackoff internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioBackoff
	val initialGet: moq.TokioDuration?
	fun initialSet(value: moq.TokioDuration?)
	@get:kotlin.jvm.JvmName("getMultiplierGet") val multiplierGet: kotlin.UInt
	@kotlin.jvm.JvmName("multiplierSet") fun multiplierSet(value: kotlin.UInt)
	val maxGet: moq.MoqTokioCliBound?
	fun maxSet(value: moq.MoqTokioCliBound?)
	val healthyGet: moq.TokioDuration?
	fun healthySet(value: moq.TokioDuration?)
	val timeoutGet: moq.MoqTokioCliBound?
	fun timeoutSet(value: moq.MoqTokioCliBound?)
	fun initial(): rust2.std.Duration
	fun max(): rust2.std.Duration?
	fun timeout(): rust2.std.Duration?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioBackoff
	}
}
class TokioClient internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.TokioClient
	fun withPublisherProducer(publish: moq.OriginProducer): moq.TokioClient
	fun withPublisherConsumer(publish: moq.OriginConsumer): moq.TokioClient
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
	fun connect(addrs: moq.MoqTokioAddrs): moq.TokioConnecting
	suspend fun close_()
	fun publish(origin: moq.OriginConsumer): moq.TokioConnecting?
	fun consume(origin: moq.OriginProducer): moq.TokioConnecting?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(TokioErrorException::class) fun new(config: moq.TokioClientConfig): moq.TokioClient
	}
}
class TokioConnecting internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.TokioConnecting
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
class TokioConnection internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioConnection
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun close_()
	fun hold(): moq.MoqTokioHold
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun drain(timeout: rust2.std.Duration)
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
class TokioError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.TokioError
	fun connectError(): moq.TokioConnectError?
	fun isAuth(): kotlin.Boolean
	@kotlin.jvm.JvmName("status") fun status(): kotlin.UShort?
}
class TokioLog internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioLog
	val levelGet: moq.Level
	fun levelSet(value: moq.Level)
	fun level(): moq.Level?
	@kotlin.jvm.Throws(TokioErrorException::class) fun init()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioLog
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(level: moq.Level): moq.TokioLog
	}
}
class TokioServer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun servePublish(origin: moq.OriginConsumer)
	fun tlsAcceptor(): moq.MoqTokioTcpTlsAcceptor?
	fun certificates(): moq.TokioTlsCertificates
	fun acceptHealth(): kotlin.collections.List<moq.MoqTokioAcceptHealth>
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun bind(): moq.TokioServerListener
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun listen(): moq.TokioServerListener
	fun localAddr(): rust2.std.SocketAddr?
	fun websocketLocalAddr(): rust2.std.SocketAddr?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(TokioErrorException::class) fun new(config: moq.TokioServerConfig): moq.TokioServer
	}
}
class AuthWatch internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun peek(): moq.AuthGrant?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun changed(): moq.AuthGrant?
}
class AuthRequests internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	suspend fun next(): moq.AuthRequest?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.AuthRequest>
}
class AuthRequest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun token(): rust2.std.Bytes
	suspend fun closed(): moq.Error
	fun accept(grant: moq.AuthGrant): moq.AuthIssued
	fun reject(code: moq.SessionError, reason: rust2.std.Str)
}
class AuthIssued internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun update(grant: moq.AuthGrant)
	fun revoke(code: moq.SessionError, reason: rust2.std.Str)
	suspend fun closed(): moq.Error
}
class AuthGrant internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.AuthGrant
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val publishGet: moq.Prefixes
	fun publishSet(value: moq.Prefixes)
	val subscribeGet: moq.Prefixes
	fun subscribeSet(value: moq.Prefixes)
	@get:kotlin.jvm.JvmName("getExpiresGet") val expiresGet: moq.ClockWall?
	@kotlin.jvm.JvmName("expiresSet") fun expiresSet(value: moq.ClockWall?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.AuthGrant
		@kotlin.jvm.JvmStatic fun all(): moq.AuthGrant
	}
}
class AuthHandle internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.AuthHandle
	fun grant(): moq.AuthWatch
	@kotlin.jvm.Throws(ErrorException::class) fun add(token: rust2.std.Bytes): moq.AuthCredential
	fun authorize(grant: moq.AuthGrant)
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.AuthHandle
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.AuthHandle
	}
}
class AuthCredential internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.AuthCredential
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun grant(): moq.AuthWatch
	suspend fun closed(): moq.Error
	@kotlin.jvm.Throws(ErrorException::class) suspend fun answered()
}
class AuthToken internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.AuthToken
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun asStr(): rust2.std.Str
}
class AuthTokens internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.AuthTokens
	fun handle_(): moq.AuthHandle
	fun set(tokens: kotlin.collections.List<moq.AuthToken>)
	@kotlin.jvm.Throws(ErrorException::class) suspend fun answered()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(tokens: kotlin.collections.List<moq.AuthToken>): moq.AuthTokens
	}
}
class GoawayGoaway internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.GoawayGoaway
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun withTimeout(timeout: rust2.std.Duration?): moq.GoawayGoaway
	fun uri(): rust2.std.Str
	fun timeout(): rust2.std.Duration?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.GoawayGoaway
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.GoawayGoaway
		@kotlin.jvm.JvmStatic fun redirect(uri: rust2.std.Str): moq.GoawayGoaway
	}
}
class GoawayConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.GoawayConsumer
	@kotlin.jvm.Throws(ErrorException::class) suspend fun poll(): moq.GoawayGoaway
}
class PathRelative internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.PathRelative
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun asStr(): rust2.std.Str
	fun isEmpty(): kotlin.Boolean
	@kotlin.jvm.JvmName("len-kotlin") fun len(): rust2.std.USize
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
class ReconnectDialError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun url(): moq.Url
	fun failure(): moq.TokioError?
	fun present(tokens: kotlin.collections.List<moq.AuthToken>)
	fun fail(err: moq.TokioError)
}
class ReconnectDialsError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.ReconnectDialsError
	suspend fun next(): moq.ReconnectDialError?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.ReconnectDialError>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.ReconnectDialsError
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.ReconnectDialsError
	}
}
class ServerHandshake internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun path(): rust2.std.Str
	fun role(): moq.SetupRole?
	@kotlin.jvm.JvmName("peerNode") fun peerNode(): rust2.std.NonZeroU64?
	fun peerImplementation(): rust2.std.Str?
	fun auth(): moq.AuthHandle
	fun requests(): moq.AuthRequests
	fun token(): moq.SetupToken?
	fun withPublisherProducer(publish: moq.OriginProducer): moq.ServerHandshake
	fun withPublisherConsumer(publish: moq.OriginConsumer): moq.ServerHandshake
	fun withSubscriber(subscribe: moq.OriginProducer): moq.ServerHandshake
	@kotlin.jvm.JvmName("withPeerNode-kotlin") fun withPeerNode(node: rust2.std.NonZeroU64): moq.ServerHandshake
	fun withStats(stats: moq.StatsSession): moq.ServerHandshake
	fun withLimits(limits: moq.SessionLimits): moq.ServerHandshake
	@kotlin.jvm.JvmName("withCost-kotlin") fun withCost(cost: moq.OriginCost): moq.ServerHandshake
	@kotlin.jvm.JvmName("withReceiveWindow-kotlin") fun withReceiveWindow(window: rust2.std.NonZeroU64): moq.ServerHandshake
	suspend fun expired()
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
class StatsTier internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.StatsTier
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun label(): moq.Path
	fun asStr(): rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsTier
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(label: moq.Path): moq.StatsTier
	}
}
class StatsSnapshot internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.StatsSnapshot
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun control(): kotlin.collections.List<kotlin.Triple<moq.StatsTier, moq.StatsMessage, moq.StatsTotals>>
	fun traffic(): kotlin.collections.List<kotlin.Triple<moq.StatsTier, moq.StatsRole, moq.StatsTraffic>>
	fun sessions(): kotlin.collections.List<kotlin.Pair<moq.StatsTier, moq.StatsPresence>>
	fun activity(): kotlin.collections.List<kotlin.Pair<moq.StatsTier, moq.StatsActivity>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsSnapshot
	}
}
class StatsReport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.StatsReport
	val trafficGet: kotlin.collections.List<moq.StatsTrafficEntry>
	fun trafficSet(value: kotlin.collections.List<moq.StatsTrafficEntry>)
	val sessionsGet: kotlin.collections.List<moq.StatsSessionEntry>
	fun sessionsSet(value: kotlin.collections.List<moq.StatsSessionEntry>)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsReport
	}
}
class StatsTrafficEntry internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.StatsTrafficEntry
	val pathGet: moq.Path
	fun pathSet(value: moq.Path)
	val tierGet: moq.StatsTier
	fun tierSet(value: moq.StatsTier)
	val publisherGet: moq.StatsTraffic
	fun publisherSet(value: moq.StatsTraffic)
	val subscriberGet: moq.StatsTraffic
	fun subscriberSet(value: moq.StatsTraffic)
	val announcedGet: moq.StatsAnnounced
	fun announcedSet(value: moq.StatsAnnounced)
	val closedGet: kotlin.Boolean
	fun closedSet(value: kotlin.Boolean)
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
class StatsSessionEntry internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.StatsSessionEntry
	val tierGet: moq.StatsTier
	fun tierSet(value: moq.StatsTier)
	val rootGet: moq.Path
	fun rootSet(value: moq.Path)
	val labelGet: moq.Path
	fun labelSet(value: moq.Path)
	val presenceGet: moq.StatsPresence
	fun presenceSet(value: moq.StatsPresence)
	val closedGet: kotlin.Boolean
	fun closedSet(value: kotlin.Boolean)
}
class StatsConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.StatsConfig
	val excludeGet: moq.Prefixes
	fun excludeSet(value: moq.Prefixes)
	val excludeRootedGet: moq.Prefixes
	fun excludeRootedSet(value: moq.Prefixes)
	fun withExclude(prefix: moq.Prefix): moq.StatsConfig
	fun withExcludeRooted(prefix: moq.Prefix): moq.StatsConfig
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsConfig
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.StatsConfig
	}
}
class StatsRegistry internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.StatsRegistry
	fun isEnabled(): kotlin.Boolean
	fun tier(tier: moq.StatsTier): moq.StatsHandle
	fun snapshot(): moq.StatsSnapshot
	@kotlin.jvm.JvmName("report-kotlin") fun report(report: moq.StatsReport, now: moq.ClockInstant)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsRegistry
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(config: moq.StatsConfig): moq.StatsRegistry
		@kotlin.jvm.JvmStatic fun disabled(): moq.StatsRegistry
	}
}
class StatsHandle internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.StatsHandle
	fun refuse(refusal: moq.StatsRefusal)
	fun session(session: moq.StatsSessionInfo): moq.StatsSession
	fun request(request: moq.StatsSessionInfo): moq.StatsSession
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsHandle
	}
}
class StatsRefusal internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.StatsRefusal
	val labelGet: moq.Path
	fun labelSet(value: moq.Path)
	val reasonGet: moq.StatsRefusalKind
	fun reasonSet(value: moq.StatsRefusalKind)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(label: moq.Path, reason: moq.StatsRefusalKind): moq.StatsRefusal
	}
}
class StatsSessionInfo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.StatsSessionInfo
	val labelGet: moq.Path
	fun labelSet(value: moq.Path)
	val rootGet: moq.Path
	fun rootSet(value: moq.Path)
	fun withRoot(root: moq.Path): moq.StatsSessionInfo
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(label: moq.Path): moq.StatsSessionInfo
	}
}
class StatsWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsWire
	}
}
class StatsSession internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.StatsSession
	fun wire(counters: moq.TransportWire): moq.StatsWire
	fun retag(tier: moq.StatsTier, label: moq.Path)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsSession
	}
}
class StatsBill internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.StatsBill
	@kotlin.jvm.JvmName("deliver") fun deliver(bytes: kotlin.ULong)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.StatsBill
	}
}
class TransportWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TransportWire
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
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TransportWire
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.TransportWire
	}
}
class TransportProbe internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TransportProbe
	@kotlin.jvm.JvmName("target-kotlin") fun target(): moq.BandwidthRate
	@kotlin.jvm.JvmName("setTarget-kotlin") fun setTarget(rate: moq.BandwidthRate)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TransportProbe
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.TransportProbe
	}
}
class BandwidthLimit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.BandwidthLimit
	fun set(cap: moq.BandwidthCap?)
	fun get(): moq.BandwidthCap?
	suspend fun changed(): moq.BandwidthCap?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.BandwidthLimit
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(cap: moq.BandwidthCap?): moq.BandwidthLimit
	}
}
class BandwidthDemand internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.BandwidthDemand
	fun wanted(): kotlin.Boolean
	@kotlin.jvm.Throws(ErrorException::class) suspend fun wantedChanged(): kotlin.Boolean
}
class BandwidthReservation internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("rate") fun rate(): moq.BandwidthRate?
	fun consume(): moq.BandwidthConsumer
	@kotlin.jvm.JvmName("update-kotlin") fun update(max: moq.BandwidthRate)
}
class BandwidthViewer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("rate") fun rate(): moq.BandwidthRate?
	fun consume(): moq.BandwidthConsumer
	@kotlin.jvm.JvmName("update-kotlin") @kotlin.jvm.Throws(ErrorException::class) fun update(max: moq.BandwidthRate)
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
class BandwidthProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.BandwidthProducer
	@kotlin.jvm.JvmName("set") @kotlin.jvm.Throws(ErrorException::class) fun set(bitrate: moq.BandwidthRate?)
	fun consume(): moq.BandwidthConsumer
	fun weak(): moq.BandwidthWeak
	fun demand(): moq.BandwidthDemand
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.BandwidthProducer
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.BandwidthProducer
	}
}
class BandwidthWeak internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.BandwidthWeak
	fun consume(): moq.BandwidthConsumer
}
class BandwidthAllocator internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.BandwidthAllocator
	@kotlin.jvm.JvmName("setTarget") fun setTarget(target: moq.BandwidthRate?)
	@kotlin.jvm.JvmName("reserve-kotlin") fun reserve(track: moq.TrackDemand, max: moq.BandwidthRate): moq.BandwidthReservation
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.BandwidthAllocator
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(estimate: moq.BandwidthConsumer): moq.BandwidthAllocator
		@kotlin.jvm.JvmStatic fun unlimited(): moq.BandwidthAllocator
	}
}
class BandwidthViewers internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.BandwidthViewers
	@kotlin.jvm.JvmName("watch-kotlin") @kotlin.jvm.Throws(ErrorException::class) fun watch(max: moq.BandwidthRate): moq.BandwidthViewer
	@kotlin.jvm.JvmName("setTarget") @kotlin.jvm.Throws(ErrorException::class) fun setTarget(target: moq.BandwidthRate?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.BandwidthViewers
		@kotlin.jvm.JvmStatic @get:kotlin.jvm.JvmName("getMAXTARGET-kotlin") val MAXTARGET: moq.BandwidthRate
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(estimate: moq.BandwidthWeak): moq.BandwidthViewers
	}
}
class BandwidthConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.BandwidthConsumer
	@kotlin.jvm.JvmName("peek") fun peek(): moq.BandwidthRate?
	fun probed(): kotlin.Boolean
	@kotlin.jvm.JvmName("changed") @kotlin.jvm.Throws(ErrorException::class) suspend fun changed(): moq.BandwidthRate?
}
class BroadcastDatagramRequests internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.BroadcastDatagramRequests
	@kotlin.jvm.Throws(ErrorException::class) suspend fun requested(): moq.DatagramRequest
}
class BroadcastConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.BroadcastConsumer
	@kotlin.jvm.Throws(ErrorException::class) fun tracks(): moq.BroadcastTracks
	fun info(): moq.BroadcastInfo
	@kotlin.jvm.Throws(ErrorException::class) fun track(name: rust2.std.Str): moq.TrackConsumer
	@kotlin.jvm.Throws(ErrorException::class) fun meta(name: rust2.std.Str): moq.MetaConsumer
	@kotlin.jvm.Throws(ErrorException::class) fun datagrams(name: rust2.std.Str): moq.DatagramConsumer
	fun isClosed(): kotlin.Boolean
	suspend fun closed()
	fun isClone(other: moq.BroadcastConsumer): kotlin.Boolean
}
class BroadcastDemand internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.BroadcastDemand
	fun wanted(): kotlin.Boolean
	@kotlin.jvm.Throws(ErrorException::class) suspend fun wantedChanged(): kotlin.Boolean
}
class BroadcastInfo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.BroadcastInfo
	val poolGet: moq.CachePool
	fun poolSet(value: moq.CachePool)
	val cacheDurationGet: rust2.std.Duration?
	fun cacheDurationSet(value: rust2.std.Duration?)
	val pathGet: moq.Path
	fun pathSet(value: moq.Path)
	val identityGet: moq.Identity?
	fun identitySet(value: moq.Identity?)
	fun produce(): moq.BroadcastProducer
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.BroadcastInfo
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.BroadcastInfo
	}
}
class BroadcastProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.BroadcastProducer
	fun info(): moq.BroadcastInfo
	fun demand(): moq.BroadcastDemand
	fun createTrack(name: rust2.std.Str, info: moq.TrackInfo?): moq.TrackProducer?
	fun createDatagrams(name: rust2.std.Str, info: moq.DatagramInfo): moq.DatagramProducer?
	fun reserveTrack(name: rust2.std.Str): moq.TrackRequest?
	fun reserveUnlistedTrack(name: rust2.std.Str): moq.TrackRequest?
	fun uniqueTrack(suffix: rust2.std.Str, info: moq.TrackInfo?): moq.TrackProducer
	fun uniqueName(suffix: rust2.std.Str): rust2.std.Str
	fun requests(): moq.BroadcastRequests
	fun consume(): moq.BroadcastConsumer
	fun close_()
	fun isClone(other: moq.BroadcastProducer): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(info: moq.BroadcastInfo): moq.BroadcastProducer
	}
}
class BroadcastRequests internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.BroadcastRequests
	fun info(): moq.BroadcastInfo
	@kotlin.jvm.Throws(ErrorException::class) suspend fun requestedTrack(): moq.TrackRequest
	fun consume(): moq.BroadcastConsumer
	fun datagrams(): moq.BroadcastDatagramRequests
	@kotlin.jvm.Throws(ErrorException::class) fun lister(): moq.BroadcastLister
	suspend fun closed()
	fun isClone(other: moq.BroadcastRequests): kotlin.Boolean
}
class BroadcastLister internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(ErrorException::class) suspend fun pollWanted()
	@kotlin.jvm.Throws(ErrorException::class) suspend fun pollUnwanted()
	@kotlin.jvm.Throws(ErrorException::class) fun add(name: rust2.std.Str, info: moq.TrackInfo)
	@kotlin.jvm.Throws(ErrorException::class) fun remove(kind: moq.BroadcastKind, name: rust2.std.Str)
	@kotlin.jvm.Throws(ErrorException::class) fun finish(kind: moq.BroadcastKind, name: rust2.std.Str)
	fun synced()
	fun clear()
	fun end()
	fun abort(err: moq.Error)
}
class BroadcastTracks internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(ErrorException::class) suspend fun next(): moq.BroadcastTracksEvent?
	fun broadcast(): moq.BroadcastConsumer
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.BroadcastTracksEvent>
}
class BroadcastTracksEvent internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.BroadcastTracksEvent
}
class CacheConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.CacheConfig
	@kotlin.jvm.JvmName("withCapacity") fun withCapacity(capacity: kotlin.ULong?): moq.CacheConfig
	fun withExpiry(expiry: rust2.std.Duration?): moq.CacheConfig
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.CacheConfig
	}
}
class CachePool internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.CachePool
	@kotlin.jvm.JvmName("capacity") fun capacity(): kotlin.ULong?
	@kotlin.jvm.JvmName("used") fun used(): kotlin.ULong
	@kotlin.jvm.JvmName("pinned") fun pinned(): kotlin.ULong
	@kotlin.jvm.JvmName("resize") fun resize(capacity: kotlin.ULong?)
	fun expiry(): rust2.std.Duration?
	@kotlin.jvm.JvmName("poll-kotlin") fun poll(now: moq.ClockInstant, waiter: moq.Waiter): moq.ClockInstant?
	fun downgrade(): moq.CachePoolWeak
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.CachePool
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(config: moq.CacheConfig): moq.CachePool
		@kotlin.jvm.JvmStatic fun unbounded(): moq.CachePool
	}
}
class CachePoolWeak internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.CachePoolWeak
	fun upgrade(): moq.CachePool?
}
class DatagramProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.DatagramProducer
	fun name(): rust2.std.Str
	fun info(): moq.DatagramInfo
	@kotlin.jvm.Throws(ErrorException::class) fun write(datagram: moq.DatagramDatagram)
	fun consume(): moq.DatagramConsumer
	fun finish()
	fun abort(err: moq.Error)
	fun priority(): kotlin.Byte?
	suspend fun priorityChanged(): kotlin.Byte?
}
class DatagramRequest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun priority(): kotlin.Byte?
	fun accept(info: moq.DatagramInfo): moq.DatagramProducer
	fun reject(err: moq.Error)
}
class DatagramConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.DatagramConsumer
	fun name(): rust2.std.Str
	@kotlin.jvm.Throws(ErrorException::class) suspend fun info(): moq.DatagramInfo
	@kotlin.jvm.Throws(ErrorException::class) suspend fun recv(): moq.DatagramDatagram?
	fun priority(): kotlin.Byte
	fun setPriority(priority: kotlin.Byte)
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
class FrameProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun group(): moq.GroupProducer
	@kotlin.jvm.JvmName("remaining-kotlin") fun remaining(): rust2.std.USize
	@kotlin.jvm.Throws(ErrorException::class) fun write(chunk: rust2.std.Bytes)
	@kotlin.jvm.Throws(ErrorException::class) fun finish(): moq.GroupProducer
	fun abort()
	@get:kotlin.jvm.JvmName("getSizeGet") val sizeGet: kotlin.ULong
	val timestampGet: moq.Timestamp
}
class FrameConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.FrameConsumer
	@kotlin.jvm.Throws(ErrorException::class) suspend fun readChunk(): rust2.std.Bytes?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun readAll(): rust2.std.Bytes
	@get:kotlin.jvm.JvmName("getSizeGet") val sizeGet: kotlin.ULong
	val timestampGet: moq.Timestamp
}
class GroupProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("timescale") fun timescale(): moq.Timescale?
	@kotlin.jvm.Throws(ErrorException::class) fun writeFrame(frame: moq.FrameFrame)
	@kotlin.jvm.Throws(ErrorException::class) fun createFrame(frame: moq.FrameInfo): moq.FrameProducer
	@kotlin.jvm.JvmName("finishAt") @kotlin.jvm.Throws(ErrorException::class) fun finishAt(end: kotlin.ULong): moq.GroupFinished
	@kotlin.jvm.Throws(ErrorException::class) fun finish(): moq.GroupFinished
	fun abort()
	fun skip()
	suspend fun ready(frame: moq.FrameInfo)
	@kotlin.jvm.JvmName("frameCount-kotlin") fun frameCount(): rust2.std.USize
	fun latest(): moq.Timestamp?
	fun consume(): moq.GroupConsumer
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun demand(): moq.GroupDemand
	@get:kotlin.jvm.JvmName("getStartGet") val startGet: kotlin.ULong
}
class GroupFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("frameCount-kotlin") fun frameCount(): rust2.std.USize
	fun consume(): moq.GroupConsumer
	@get:kotlin.jvm.JvmName("getStartGet") val startGet: kotlin.ULong
}
class GroupDemand internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.GroupDemand
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
	fun wanted(): kotlin.Boolean
	@kotlin.jvm.Throws(ErrorException::class) suspend fun wantedChanged(): kotlin.Boolean
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
}
class GroupConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.GroupConsumer
	@kotlin.jvm.JvmName("timescale") fun timescale(): moq.Timescale?
	@kotlin.jvm.JvmName("created-kotlin") fun created(): moq.ClockInstant
	@kotlin.jvm.JvmName("index") fun index(): kotlin.ULong
	fun withRange(frames: moq.BoundsU64): moq.GroupConsumer
	@kotlin.jvm.JvmName("skipTo") fun skipTo(index: kotlin.ULong)
	@kotlin.jvm.JvmName("frameCount-kotlin") fun frameCount(): rust2.std.USize
	@kotlin.jvm.JvmName("end") fun end(): kotlin.ULong?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun nextFrame(): moq.FrameConsumer?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun readFrame(): moq.FrameFrame?
	@kotlin.jvm.JvmName("finished") @kotlin.jvm.Throws(ErrorException::class) suspend fun finished(): kotlin.ULong
	@get:kotlin.jvm.JvmName("getStartGet") val startGet: kotlin.ULong
}
class GroupFetch internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.GroupFetch
	val priorityGet: kotlin.Byte
	fun prioritySet(value: kotlin.Byte)
	fun withPriority(priority: kotlin.Byte): moq.GroupFetch
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.GroupFetch
	}
}
class MetaSubscriber internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun info(): moq.TrackInfo
	fun name(): rust2.std.Str
	fun broadcast(): moq.BroadcastInfo
	fun control(): moq.TrackControl
	@kotlin.jvm.Throws(ErrorException::class) suspend fun recvGroup(): moq.MetaGroup?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun finished(): moq.TrackPosition
	@kotlin.jvm.Throws(ErrorException::class) fun update(subscription: moq.TrackSubscription)
}
class MetaGroup internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	@kotlin.jvm.JvmName("index") fun index(): kotlin.ULong
	@kotlin.jvm.Throws(ErrorException::class) suspend fun nextHeader(): moq.FrameInfo?
	@get:kotlin.jvm.JvmName("getStartGet") val startGet: kotlin.ULong
}
class MetaConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MetaConsumer
	fun name(): rust2.std.Str
	fun broadcast(): moq.BroadcastInfo
	@kotlin.jvm.Throws(ErrorException::class) suspend fun subscribe(subscription: moq.TrackSubscription?): moq.MetaSubscriber
}
class TrackFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	fun requests(): moq.TrackRequests
	@kotlin.jvm.Throws(ErrorException::class) fun abort(err: moq.Error)
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun consume(): moq.TrackConsumer
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
}
class TrackRequests internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.TrackRequests
	fun name(): rust2.std.Str
	@kotlin.jvm.Throws(ErrorException::class) suspend fun requestedFill(): moq.TrackFillGroups
	fun demand(): moq.TrackDemand
	@kotlin.jvm.Throws(ErrorException::class) fun createGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun claimGroup(frame: moq.FrameFrame): moq.GroupProducer?
	@kotlin.jvm.Throws(ErrorException::class) fun createFrame(frame: moq.FrameInfo): moq.FrameProducer
	@kotlin.jvm.JvmName("hasGroup") fun hasGroup(start: kotlin.ULong): kotlin.Boolean
	fun dropGroups(groups: moq.RangeU64)
	fun skipGroups(groups: moq.RangeU64)
}
class TrackDemand internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.TrackDemand
	fun name(): rust2.std.Str
	fun wanted(): kotlin.Boolean
	@kotlin.jvm.Throws(ErrorException::class) suspend fun wantedChanged(): kotlin.Boolean
	@kotlin.jvm.Throws(ErrorException::class) suspend fun refresh()
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
}
class TrackSubscriber internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun bill(): moq.StatsBill
	fun info(): moq.TrackInfo
	fun name(): rust2.std.Str
	fun broadcast(): moq.BroadcastInfo
	fun control(): moq.TrackControl
	@kotlin.jvm.Throws(ErrorException::class) suspend fun recvGroup(): moq.GroupConsumer?
	fun ordered(): moq.TrackOrdered
	fun isClone(other: moq.TrackSubscriber): kotlin.Boolean
	@kotlin.jvm.JvmName("floor") fun floor(): kotlin.ULong?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
	@kotlin.jvm.Throws(ErrorException::class) suspend fun finished(): moq.TrackPosition
	fun withRange(groups: moq.BoundsU64): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription
	@kotlin.jvm.Throws(ErrorException::class) fun update(subscription: moq.TrackSubscription)
	suspend fun largest(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun newestGroup(): moq.GroupConsumer?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun refresh()
}
class TrackOrdered internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun info(): moq.TrackInfo
	fun name(): rust2.std.Str
	fun broadcast(): moq.BroadcastInfo
	@kotlin.jvm.Throws(ErrorException::class) suspend fun nextGroup(): moq.GroupConsumer?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun nextItem(): moq.TrackItem?
	fun control(): moq.TrackControl
	@kotlin.jvm.Throws(ErrorException::class) suspend fun refresh()
	fun subscription(): moq.TrackSubscription
	@kotlin.jvm.Throws(ErrorException::class) fun update(subscription: moq.TrackSubscription)
	@kotlin.jvm.Throws(ErrorException::class) suspend fun finished(): moq.TrackPosition
	suspend fun largest(): moq.TrackPosition?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
	fun isClone(other: moq.TrackOrdered): kotlin.Boolean
}
class TrackItem internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
}
class TrackRequest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun consume(): moq.TrackConsumer
	fun requests(): moq.TrackRequests
	fun demand(): moq.TrackDemand
	fun accept(info: moq.TrackInfo?): moq.TrackProducer
	fun reject(err: moq.Error)
	fun subscription(): moq.TrackSubscription?
	suspend fun subscriptionChanged(): moq.TrackSubscription?
}
class TrackInfo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TrackInfo
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getTimescaleGet") val timescaleGet: moq.Timescale?
	@kotlin.jvm.JvmName("timescaleSet") fun timescaleSet(value: moq.Timescale?)
	val maxAgeGet: rust2.std.Duration?
	fun maxAgeSet(value: rust2.std.Duration?)
	val priorityGet: kotlin.Byte
	fun prioritySet(value: kotlin.Byte)
	val compressionGet: moq.TrackCompression
	fun compressionSet(value: moq.TrackCompression)
	val refreshGet: moq.TrackRefresh
	fun refreshSet(value: moq.TrackRefresh)
	@kotlin.jvm.JvmName("withTimescale") fun withTimescale(timescale: moq.Timescale?): moq.TrackInfo
	fun withMaxAge(maxAge: rust2.std.Duration?): moq.TrackInfo
	fun withPriority(priority: kotlin.Byte): moq.TrackInfo
	fun withCompression(compression: moq.TrackCompression): moq.TrackInfo
	fun withRefresh(refresh: moq.TrackRefresh): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun rescale(timestamp: moq.Timestamp): moq.Timestamp
	@kotlin.jvm.JvmName("rescaleIn") @kotlin.jvm.Throws(ErrorException::class) fun rescaleIn(timestamp: moq.Timestamp, key: kotlin.ULong): moq.Timestamp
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
class TrackProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.TrackProducer
	fun name(): rust2.std.Str
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	@kotlin.jvm.Throws(ErrorException::class) fun writeFrame(frame: moq.FrameFrame)
	@kotlin.jvm.Throws(ErrorException::class) fun finish(): moq.TrackFinished
	@kotlin.jvm.Throws(ErrorException::class) fun fail(err: moq.Error): moq.TrackFinished
	@kotlin.jvm.Throws(ErrorException::class) fun finishAt(end: moq.TrackPosition)
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) fun abort(err: moq.Error)
	fun abandon()
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun demand(): moq.TrackDemand
	fun consume(): moq.TrackConsumer
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun subscriptionChanged(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class TrackAbortHandle internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.TrackAbortHandle
	fun isClosed(): kotlin.Boolean
	fun abort(err: moq.Error)
}
class TrackConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.TrackConsumer
	fun unmetered(): moq.TrackConsumer
	fun name(): rust2.std.Str
	fun broadcast(): moq.BroadcastInfo
	@kotlin.jvm.Throws(ErrorException::class) suspend fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	@kotlin.jvm.JvmName("fetchGroup") @kotlin.jvm.Throws(ErrorException::class) suspend fun fetchGroup(key: kotlin.ULong, options: moq.GroupFetch?): moq.GroupConsumer
	@kotlin.jvm.Throws(ErrorException::class) suspend fun info(): moq.TrackInfo
	suspend fun largest(): moq.TrackPosition?
}
class TrackControl internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.TrackControl
	fun subscription(): moq.TrackSubscription
	@kotlin.jvm.Throws(ErrorException::class) fun update(subscription: moq.TrackSubscription)
	@kotlin.jvm.Throws(ErrorException::class) suspend fun refresh()
}
class TrackSubscription internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TrackSubscription
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val rangesGet: kotlin.collections.List<moq.TrackRange>
	fun rangesSet(value: kotlin.collections.List<moq.TrackRange>)
	fun withRanges(ranges: kotlin.collections.List<moq.TrackRange>): moq.TrackSubscription
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TrackSubscription
	}
}
class TrackFillGroups internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.TrackFillGroups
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
	@kotlin.jvm.JvmName("wantedChanged") suspend fun wantedChanged(): kotlin.ULong?
}
class OriginFollowing internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(ErrorException::class) suspend fun available(): moq.BroadcastConsumer?
}
class OriginClaim internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.OriginClaim
	fun identity(): moq.Identity
	@kotlin.jvm.Throws(ErrorException::class) fun announce()
	fun withdraw()
	fun isAnnounced(): kotlin.Boolean
	@kotlin.jvm.JvmName("setCost-kotlin") @kotlin.jvm.Throws(ErrorException::class) fun setCost(cost: moq.OriginCost)
	@kotlin.jvm.Throws(ErrorException::class) fun setAuth(auth: moq.AuthCredential?)
	suspend fun requested(): moq.OriginRequest?
}
class OriginConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.OriginConfig
	@get:kotlin.jvm.JvmName("getMaxHopsGet-kotlin") val maxHopsGet: rust2.std.NonZeroUSize
	@kotlin.jvm.JvmName("maxHopsSet-kotlin") fun maxHopsSet(value: rust2.std.NonZeroUSize)
	val poolGet: moq.CachePool
	fun poolSet(value: moq.CachePool)
	val cacheDurationGet: rust2.std.Duration?
	fun cacheDurationSet(value: rust2.std.Duration?)
	val proxyGet: kotlin.Boolean
	fun proxySet(value: kotlin.Boolean)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.OriginConfig
	}
}
class OriginConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.OriginConsumer
	@kotlin.jvm.JvmName("node-kotlin") fun node(): rust2.std.NonZeroU64
	fun local(): moq.OriginConsumer
	fun withHidden(hidden: kotlin.Boolean): moq.OriginConsumer
	fun covering(): moq.OriginConsumer
	@kotlin.jvm.Throws(ErrorException::class) fun exclude(prefix: rust2.std.Str): moq.OriginConsumer
	fun withStats(session: moq.StatsSession): moq.OriginConsumer
	fun announced(): moq.AnnounceConsumer
	fun routes(): moq.OriginRoutes
	fun consume(): moq.OriginConsumer
	@kotlin.jvm.Throws(ErrorException::class) fun follow(path: rust2.std.Str, identity: moq.Identity?): moq.OriginFollowing
	@kotlin.jvm.Throws(ErrorException::class) fun scope(root: rust2.std.Str, prefixes: moq.Prefixes): moq.OriginConsumer
	@kotlin.jvm.Throws(ErrorException::class) suspend fun request(path: rust2.std.Str, identity: moq.Identity?): moq.BroadcastConsumer
	fun root(): moq.Path
	fun allowed(): moq.Prefixes
	@kotlin.jvm.Throws(ErrorException::class) fun absolute(path: rust2.std.Str): moq.Path
}
class OriginDriver internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("poll-kotlin") @kotlin.jvm.Throws(ErrorException::class) fun poll(now: moq.ClockInstant, waiter: moq.Waiter): moq.ClockInstant?
}
class OriginProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.OriginProducer
	fun withStats(session: moq.StatsSession): moq.OriginProducer
	fun withLink(link: moq.OriginLink): moq.OriginProducer
	@kotlin.jvm.JvmName("withPriority-kotlin") fun withPriority(priority: moq.OriginPriority): moq.OriginProducer
	fun config(): moq.OriginConfig
	@kotlin.jvm.JvmName("node-kotlin") fun node(): rust2.std.NonZeroU64
	@kotlin.jvm.JvmName("isOwn-kotlin") fun isOwn(id: rust2.std.NonZeroU64): kotlin.Boolean
	@kotlin.jvm.Throws(ErrorException::class) fun route(path: rust2.std.Str, options: moq.OriginRouteOptions): moq.OriginRoute
	@kotlin.jvm.Throws(ErrorException::class) fun claim(prefix: rust2.std.Str, options: moq.OriginRouteOptions): moq.OriginClaim
	@kotlin.jvm.Throws(ErrorException::class) fun scope(root: rust2.std.Str, prefixes: moq.Prefixes): moq.OriginProducer
	@kotlin.jvm.Throws(ErrorException::class) fun exclude(prefix: rust2.std.Str): moq.OriginProducer
	@kotlin.jvm.Throws(ErrorException::class) fun mount(at: rust2.std.Str, target: rust2.std.Str): moq.OriginProducer
	fun consume(): moq.OriginConsumer
	fun root(): moq.Path
	fun allowed(): moq.Prefixes
	@kotlin.jvm.Throws(ErrorException::class) fun absolute(path: rust2.std.Str): moq.Path
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(config: moq.OriginConfig): kotlin.Pair<moq.OriginProducer, moq.OriginDriver>
	}
}
class OriginRequest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun path(): moq.Path
	@kotlin.jvm.Throws(ErrorException::class) fun route(options: moq.OriginRouteOptions): moq.OriginRoute
	fun serveProducer(broadcast: moq.BroadcastProducer)
	fun serveConsumer(broadcast: moq.BroadcastConsumer)
	fun reject(err: moq.Error)
	suspend fun unwanted()
}
class OriginRoute internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.OriginRoute
	fun broadcast(): moq.BroadcastProducer
	fun identity(): moq.Identity
	@kotlin.jvm.Throws(ErrorException::class) fun announce()
	fun withdraw()
	fun isAnnounced(): kotlin.Boolean
	@kotlin.jvm.JvmName("setCost-kotlin") @kotlin.jvm.Throws(ErrorException::class) fun setCost(cost: moq.OriginCost)
	@kotlin.jvm.Throws(ErrorException::class) fun setAuth(auth: moq.AuthCredential?)
}
class OriginRouteInfo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.OriginRouteInfo
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun identity(): moq.Identity
	@kotlin.jvm.JvmName("cost-kotlin") fun cost(): moq.OriginCost
	fun available(): kotlin.Boolean
	fun draining(): kotlin.Boolean
}
class OriginRouteOptions internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.OriginRouteOptions
	@kotlin.jvm.JvmName("withCost-kotlin") fun withCost(cost: moq.OriginCost): moq.OriginRouteOptions
	fun withAuth(auth: moq.AuthCredential): moq.OriginRouteOptions
	@kotlin.jvm.JvmName("withIdentity") fun withIdentity(identity: moq.Identity, epoch: kotlin.ULong): moq.OriginRouteOptions
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.OriginRouteOptions
		@kotlin.jvm.JvmStatic fun hidden(): moq.OriginRouteOptions
	}
}
class OriginRouteEvent internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.OriginRouteEvent
	val kindGet: moq.OriginRouteKind
	fun kindSet(value: moq.OriginRouteKind)
	val announceGet: moq.AnnounceAnnounce
	fun announceSet(value: moq.AnnounceAnnounce)
}
class OriginRoutes internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	suspend fun next(): moq.OriginRouteEvent?
	fun tryNext(): moq.OriginRouteEvent?
	fun isClosed(): kotlin.Boolean
	suspend fun pollSynced()
	fun root(): moq.Path
	@kotlin.jvm.Throws(ErrorException::class) fun absolute(prefix: rust2.std.Str): moq.Path
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.OriginRouteEvent>
}
class AnnounceConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	suspend fun next(): moq.AnnounceEvent?
	fun tryNext(): moq.AnnounceEvent?
	fun isClosed(): kotlin.Boolean
	suspend fun pollSynced()
	fun root(): moq.Path
	@kotlin.jvm.Throws(ErrorException::class) fun absolute(prefix: rust2.std.Str): moq.Path
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.AnnounceEvent>
}
class AnnounceEvent internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.AnnounceEvent
}
class AnnounceAnnounce internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.AnnounceAnnounce
	val prefixGet: moq.Path
	fun prefixSet(value: moq.Path)
	val routeGet: moq.OriginRouteInfo
	fun routeSet(value: moq.OriginRouteInfo)
}
class HangStatsSnapshot internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangStatsSnapshot
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val transportGet: moq.HangStatsTransport
	fun transportSet(value: moq.HangStatsTransport)
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangStatsSnapshot
	}
}
class HangStatsSnapshotString internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangStatsSnapshotString
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val transportGet: moq.HangStatsTransport
	fun transportSet(value: moq.HangStatsTransport)
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>)
	val extGet: rust2.std.Str
	fun extSet(value: rust2.std.Str)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangStatsSnapshotString
	}
}
class HangStatsRendition internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangStatsRendition
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getFramesGet") val framesGet: kotlin.ULong
	@kotlin.jvm.JvmName("framesSet") fun framesSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getBytesGet") val bytesGet: kotlin.ULong
	@kotlin.jvm.JvmName("bytesSet") fun bytesSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getKeyframesGet") val keyframesGet: kotlin.ULong
	@kotlin.jvm.JvmName("keyframesSet") fun keyframesSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getSkippedGet") val skippedGet: kotlin.ULong
	@kotlin.jvm.JvmName("skippedSet") fun skippedSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangStatsRendition
	}
}
class HangStatsTransport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangStatsTransport
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val rttGet: rust2.std.Duration?
	fun rttSet(value: rust2.std.Duration?)
	@get:kotlin.jvm.JvmName("getRateGet") val rateGet: kotlin.ULong?
	@kotlin.jvm.JvmName("rateSet") fun rateSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getLostBytesGet") val lostBytesGet: kotlin.ULong?
	@kotlin.jvm.JvmName("lostBytesSet") fun lostBytesSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getLostPacketsGet") val lostPacketsGet: kotlin.ULong?
	@kotlin.jvm.JvmName("lostPacketsSet") fun lostPacketsSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getSentBytesGet") val sentBytesGet: kotlin.ULong?
	@kotlin.jvm.JvmName("sentBytesSet") fun sentBytesSet(value: kotlin.ULong?)
	val uptimeGet: rust2.std.Duration?
	fun uptimeSet(value: rust2.std.Duration?)
	val ageGet: rust2.std.Duration?
	fun ageSet(value: rust2.std.Duration?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangStatsTransport
	}
}
class HangEchoSnapshot internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangEchoSnapshot
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val transportGet: moq.HangStatsTransport
	fun transportSet(value: moq.HangStatsTransport)
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangEchoRendition>>
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangEchoRendition>>)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangEchoSnapshot
	}
}
class HangEchoSnapshotString internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangEchoSnapshotString
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val transportGet: moq.HangStatsTransport
	fun transportSet(value: moq.HangStatsTransport)
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangEchoRendition>>
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangEchoRendition>>)
	val extGet: rust2.std.Str
	fun extSet(value: rust2.std.Str)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangEchoSnapshotString
	}
}
class HangEchoRendition internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangEchoRendition
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getFramesGet") val framesGet: kotlin.ULong
	@kotlin.jvm.JvmName("framesSet") fun framesSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getBytesGet") val bytesGet: kotlin.ULong
	@kotlin.jvm.JvmName("bytesSet") fun bytesSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getDecodedGet") val decodedGet: kotlin.ULong
	@kotlin.jvm.JvmName("decodedSet") fun decodedSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getLateGet") val lateGet: kotlin.ULong
	@kotlin.jvm.JvmName("lateSet") fun lateSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getErrorsGet") val errorsGet: kotlin.ULong
	@kotlin.jvm.JvmName("errorsSet") fun errorsSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getStallsGet") val stallsGet: kotlin.ULong
	@kotlin.jvm.JvmName("stallsSet") fun stallsSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getUnderrunsGet") val underrunsGet: kotlin.ULong
	@kotlin.jvm.JvmName("underrunsSet") fun underrunsSet(value: kotlin.ULong)
	val stalledGet: rust2.std.Duration
	fun stalledSet(value: rust2.std.Duration)
	val arrivalGet: moq.HangEchoArrival?
	fun arrivalSet(value: moq.HangEchoArrival?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangEchoRendition
	}
}
class HangEchoArrival internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangEchoArrival
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val timestampGet: moq.Timestamp
	fun timestampSet(value: moq.Timestamp)
	@get:kotlin.jvm.JvmName("getWallGet-kotlin") val wallGet: moq.ClockWall
	@kotlin.jvm.JvmName("wallSet-kotlin") fun wallSet(value: moq.ClockWall)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") fun new(timestamp: moq.Timestamp, wall: moq.ClockWall): moq.HangEchoArrival
	}
}
class HangHealthObserver internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangHealthObserver
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val pathGet: moq.Path
	fun pathSet(value: moq.Path)
	val identityGet: moq.Identity?
	fun identitySet(value: moq.Identity?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(path: moq.Path, identity: moq.Identity?): moq.HangHealthObserver
	}
}
class HangHealthReportEchoSnapshotString internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangHealthReportEchoSnapshotString
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val observerGet: moq.HangHealthObserver
	fun observerSet(value: moq.HangHealthObserver)
	val snapshotGet: moq.HangEchoSnapshotString
	fun snapshotSet(value: moq.HangEchoSnapshotString)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(observer: moq.HangHealthObserver, snapshot: moq.HangEchoSnapshotString): moq.HangHealthReportEchoSnapshotString
	}
}
class HangHealthReportStatsSnapshotString internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangHealthReportStatsSnapshotString
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val observerGet: moq.HangHealthObserver
	fun observerSet(value: moq.HangHealthObserver)
	val snapshotGet: moq.HangStatsSnapshotString
	fun snapshotSet(value: moq.HangStatsSnapshotString)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(observer: moq.HangHealthObserver, snapshot: moq.HangStatsSnapshotString): moq.HangHealthReportStatsSnapshotString
	}
}
class HangHealthThresholds internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangHealthThresholds
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val staleGet: rust2.std.Duration
	fun staleSet(value: rust2.std.Duration)
	val transportGet: moq.HangHealthTransportThresholds
	fun transportSet(value: moq.HangHealthTransportThresholds)
	val publisherGet: moq.HangHealthPublisherThresholds
	fun publisherSet(value: moq.HangHealthPublisherThresholds)
	val viewerGet: moq.HangHealthViewerThresholds
	fun viewerSet(value: moq.HangHealthViewerThresholds)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangHealthThresholds
	}
}
class HangHealthTransportThresholds internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangHealthTransportThresholds
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val rttGet: moq.HangHealthLimitsDuration
	fun rttSet(value: moq.HangHealthLimitsDuration)
	val lossGet: moq.HangHealthLimitsF64
	fun lossSet(value: moq.HangHealthLimitsF64)
	val headroomGet: moq.HangHealthLimitsF64
	fun headroomSet(value: moq.HangHealthLimitsF64)
}
class HangHealthPublisherThresholds internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangHealthPublisherThresholds
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val skippedGet: moq.HangHealthLimitsF64
	fun skippedSet(value: moq.HangHealthLimitsF64)
}
class HangHealthViewerThresholds internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangHealthViewerThresholds
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val lateGet: moq.HangHealthLimitsF64
	fun lateSet(value: moq.HangHealthLimitsF64)
	val errorsGet: moq.HangHealthLimitsF64
	fun errorsSet(value: moq.HangHealthLimitsF64)
	val stalledGet: moq.HangHealthLimitsF64
	fun stalledSet(value: moq.HangHealthLimitsF64)
}
class HangHealthEvidence internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangHealthEvidence
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val inputGet: moq.HangHealthInput
	fun inputSet(value: moq.HangHealthInput)
	val valueGet: kotlin.Double?
	fun valueSet(value: kotlin.Double?)
	val verdictGet: moq.HangHealthVerdict
	fun verdictSet(value: moq.HangHealthVerdict)
}
class HangHealthConnection internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangHealthConnection
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val verdictGet: moq.HangHealthVerdict
	fun verdictSet(value: moq.HangHealthVerdict)
	val evidenceGet: kotlin.collections.List<moq.HangHealthEvidence>
	fun evidenceSet(value: kotlin.collections.List<moq.HangHealthEvidence>)
	val staleGet: kotlin.Boolean
	fun staleSet(value: kotlin.Boolean)
	@get:kotlin.jvm.JvmName("getLostBytesGet") val lostBytesGet: kotlin.ULong?
	@kotlin.jvm.JvmName("lostBytesSet") fun lostBytesSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getLostPacketsGet") val lostPacketsGet: kotlin.ULong?
	@kotlin.jvm.JvmName("lostPacketsSet") fun lostPacketsSet(value: kotlin.ULong?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangHealthConnection
	}
}
class HangHealthRendition internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangHealthRendition
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val verdictGet: moq.HangHealthVerdict
	fun verdictSet(value: moq.HangHealthVerdict)
	val evidenceGet: kotlin.collections.List<moq.HangHealthEvidence>
	fun evidenceSet(value: kotlin.collections.List<moq.HangHealthEvidence>)
	@get:kotlin.jvm.JvmName("getFramesGet") val framesGet: kotlin.ULong?
	@kotlin.jvm.JvmName("framesSet") fun framesSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getBytesGet") val bytesGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bytesSet") fun bytesSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangHealthRendition
	}
}
class HangCatalog_Extra_ internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalog_Extra_
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun get(name: rust2.std.Str): moq.Json?
	fun iter(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.Json>>
	@kotlin.jvm.JvmName("len-kotlin") fun len(): rust2.std.USize
	fun isEmpty(): kotlin.Boolean
	@kotlin.jvm.Throws(HangErrorException::class) fun set(name: rust2.std.Str, value: moq.Json)
	fun remove(name: rust2.std.Str): moq.Json?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalog_Extra_
	}
}
class HangCatalogSkipped internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogSkipped
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val videoGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>
	fun videoSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>)
	val audioGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>
	fun audioSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>)
	val textGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>
	fun textSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>)
	val jsonGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>
	fun jsonSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>)
	val binaryGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>
	fun binarySet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>)
	val includeGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>
	fun includeSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, kotlin.ULong>>)
	fun isEmpty(): kotlin.Boolean
	@kotlin.jvm.JvmName("version") fun version(): kotlin.ULong?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogSkipped
	}
}
class HangCatalogConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(HangErrorException::class) suspend fun pollInfo(): moq.TrackInfo
	@kotlin.jvm.Throws(HangErrorException::class) suspend fun pollNext(): moq.MoqJsonTimedCatalog?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackConsumer, delay: rust2.std.Duration): moq.HangCatalogConsumer
	}
}
class HangCatalogAudio internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogAudio
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogAudioConfig>>
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogAudioConfig>>)
	@kotlin.jvm.Throws(HangErrorException::class) fun insert(name: rust2.std.Str, config: moq.HangCatalogAudioConfig)
	fun remove(name: rust2.std.Str): moq.HangCatalogAudioConfig?
	fun isEmpty(): kotlin.Boolean
	fun enabled(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogAudioConfig>>
	fun ranked(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogAudioConfig>>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogAudio
	}
}
class HangCatalogAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogAudioConfig
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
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
	fun sameIdentity(other: moq.HangCatalogAudioConfig): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(codec: moq.HangCatalogAudioCodec, sampleRate: kotlin.UInt, channelCount: kotlin.UInt): moq.HangCatalogAudioConfig
	}
}
class HangCatalogBinary internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogBinary
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val tracksGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogBinaryConfig>>
	fun tracksSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogBinaryConfig>>)
	@kotlin.jvm.Throws(HangErrorException::class) fun insert(name: rust2.std.Str, config: moq.HangCatalogBinaryConfig)
	fun remove(name: rust2.std.Str): moq.HangCatalogBinaryConfig?
	fun isEmpty(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogBinary
	}
}
class HangCatalogBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogBinaryConfig
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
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
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(mode: moq.HangCatalogMode): moq.HangCatalogBinaryConfig
	}
}
class HangCatalogContainer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogContainer
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogContainer
	}
}
class HangCatalogEcho internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogEcho
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val pathGet: moq.PathRelative
	fun pathSet(value: moq.PathRelative)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(path: moq.PathRelative): moq.HangCatalogEcho
	}
}
class HangCatalogInclude internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogInclude
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val broadcastGet: moq.PathRelative
	fun broadcastSet(value: moq.PathRelative)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.PathRelative): moq.HangCatalogInclude
	}
}
class HangCatalogJson internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogJson
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val tracksGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogJsonConfig>>
	fun tracksSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogJsonConfig>>)
	@kotlin.jvm.Throws(HangErrorException::class) fun insert(name: rust2.std.Str, config: moq.HangCatalogJsonConfig)
	fun remove(name: rust2.std.Str): moq.HangCatalogJsonConfig?
	fun isEmpty(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogJson
	}
}
class HangCatalogJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogJsonConfig
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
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
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(mode: moq.HangCatalogMode): moq.HangCatalogJsonConfig
	}
}
class HangCatalogStats internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogStats
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val trackGet: rust2.std.Str
	fun trackSet(value: rust2.std.Str)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: rust2.std.Str): moq.HangCatalogStats
	}
}
class HangCatalogText internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogText
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogTextConfig>>
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogTextConfig>>)
	@kotlin.jvm.Throws(HangErrorException::class) fun insert(name: rust2.std.Str, config: moq.HangCatalogTextConfig)
	fun remove(name: rust2.std.Str): moq.HangCatalogTextConfig?
	fun isEmpty(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogText
	}
}
class HangCatalogTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogTextConfig
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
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
class HangCatalogColor internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogColor
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getPrimariesGet") val primariesGet: kotlin.UByte?
	@kotlin.jvm.JvmName("primariesSet") fun primariesSet(value: kotlin.UByte?)
	@get:kotlin.jvm.JvmName("getTransferGet") val transferGet: kotlin.UByte?
	@kotlin.jvm.JvmName("transferSet") fun transferSet(value: kotlin.UByte?)
	@get:kotlin.jvm.JvmName("getMatrixGet") val matrixGet: kotlin.UByte?
	@kotlin.jvm.JvmName("matrixSet") fun matrixSet(value: kotlin.UByte?)
	val rangeGet: moq.HangCatalogColorRange?
	fun rangeSet(value: moq.HangCatalogColorRange?)
	val masteringGet: moq.HangCatalogMastering?
	fun masteringSet(value: moq.HangCatalogMastering?)
	val contentLightGet: moq.HangCatalogContentLight?
	fun contentLightSet(value: moq.HangCatalogContentLight?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogColor
	}
}
class HangCatalogProjection internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogProjection
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogProjection
	}
}
class HangCatalogVideo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogVideo
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val renditionsGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogVideoConfig>>
	fun renditionsSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogVideoConfig>>)
	val displayGet: moq.HangCatalogDisplay?
	fun displaySet(value: moq.HangCatalogDisplay?)
	val rotationGet: kotlin.Double?
	fun rotationSet(value: kotlin.Double?)
	val flipGet: kotlin.Boolean?
	fun flipSet(value: kotlin.Boolean?)
	@kotlin.jvm.Throws(HangErrorException::class) fun insert(name: rust2.std.Str, config: moq.HangCatalogVideoConfig)
	fun remove(name: rust2.std.Str): moq.HangCatalogVideoConfig?
	fun isEmpty(): kotlin.Boolean
	fun enabled(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogVideoConfig>>
	fun ranked(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangCatalogVideoConfig>>
	fun orientation(config: moq.HangCatalogVideoConfig): moq.HangCatalogOrientation?
	@kotlin.jvm.Throws(HangErrorException::class) fun setProperties(properties: moq.HangCatalogVideoProperties)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogVideo
	}
}
class HangCatalogVideoProperties internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogVideoProperties
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val displayGet: moq.HangCatalogDisplay?
	fun displaySet(value: moq.HangCatalogDisplay?)
	val rotationGet: kotlin.Double?
	fun rotationSet(value: kotlin.Double?)
	val flipGet: kotlin.Boolean?
	fun flipSet(value: kotlin.Boolean?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.HangCatalogVideoProperties
	}
}
class HangCatalogVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.HangCatalogVideoConfig
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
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
	fun sameIdentity(other: moq.HangCatalogVideoConfig): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(codec: moq.HangCatalogVideoCodec): moq.HangCatalogVideoConfig
	}
}
class MuxCatalogConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) suspend fun new(broadcast: moq.BroadcastConsumer, format: moq.MuxCatalogCatalogFormat): moq.MuxCatalogConsumer
	}
}
class MuxCatalogConsumerExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) suspend fun new(broadcast: moq.BroadcastConsumer, format: moq.MuxCatalogCatalogFormat): moq.MuxCatalogConsumerExtra
	}
}
class MuxCatalogConsumerExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) suspend fun new(broadcast: moq.BroadcastConsumer, format: moq.MuxCatalogCatalogFormat): moq.MuxCatalogConsumerExt
	}
}
class MuxCatalogEstimate internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxCatalogEstimate
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val jitterGet: rust2.std.Duration?
	fun jitterSet(value: rust2.std.Duration?)
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	val delayGet: rust2.std.Duration?
	fun delaySet(value: rust2.std.Duration?)
	val framerateGet: kotlin.Double?
	fun framerateSet(value: kotlin.Double?)
	fun withJitter(jitter: rust2.std.Duration?): moq.MuxCatalogEstimate
	@kotlin.jvm.JvmName("withBitrate") fun withBitrate(bitrate: kotlin.ULong?): moq.MuxCatalogEstimate
	fun withDelay(delay: rust2.std.Duration?): moq.MuxCatalogEstimate
	fun withFramerate(framerate: kotlin.Double?): moq.MuxCatalogEstimate
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCatalogEstimate
	}
}
class MuxCatalogConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxCatalogConfig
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
class MuxCatalogConfigExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxCatalogConfigExtra
	fun withCatalogExtra(catalog: moq.HangCatalog_Extra): moq.MuxCatalogConfigExtra
	fun withCatalogExt(catalog: moq.HangCatalogExt): moq.MuxCatalogConfigExt
	fun withCatalogUnit(catalog: moq.HangCatalog): moq.MuxCatalogConfig
	fun withClock(clock: moq.MuxClock): moq.MuxCatalogConfigExtra
	fun withMaxAge(maxAge: rust2.std.Duration?): moq.MuxCatalogConfigExtra
	fun withBandwidth(bandwidth: moq.BandwidthAllocator): moq.MuxCatalogConfigExtra
}
class MuxCatalogConfigExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxCatalogConfigExt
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
class MuxCatalogProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxCatalogProducer
	fun trackInfo(priority: kotlin.Byte): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	@kotlin.jvm.Throws(MuxErrorException::class) fun mutate(f: (moq.HangCatalog) -> kotlin.Unit, timestamp: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(timestamp: moq.Timestamp): moq.MuxCatalogGuard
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
	fun isClaimedJsonConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedBinaryConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedVideoConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedAudioConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedTextConfig(name: rust2.std.Str): kotlin.Boolean
	fun stats(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonSnapshotConfig(track: moq.TrackProducer, config: moq.MuxJsonConfig, options: moq.MuxJsonOptions): moq.MuxJsonSnapshotJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonSnapshotJsonConfig(track: moq.TrackProducer, config: moq.HangCatalogJsonConfig, options: moq.MuxJsonOptions): moq.MuxJsonSnapshotJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonStreamConfig(track: moq.TrackProducer, config: moq.MuxJsonConfig): moq.MuxJsonStreamJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonStreamJsonConfig(track: moq.TrackProducer, config: moq.HangCatalogJsonConfig): moq.MuxJsonStreamJson
	@kotlin.jvm.Throws(ErrorException::class) fun consume(): moq.MuxCatalogHangConsumer
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, config: moq.MuxCatalogConfig): moq.MuxCatalogProducer
	}
}
class MuxCatalogProducerExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxCatalogProducerExtra
	fun trackInfo(priority: kotlin.Byte): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	@kotlin.jvm.Throws(MuxErrorException::class) fun mutate(f: (moq.HangCatalog_Extra) -> kotlin.Unit, timestamp: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(timestamp: moq.Timestamp): moq.MuxCatalogGuardExtra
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
	fun isClaimedJsonConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedBinaryConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedVideoConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedAudioConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedTextConfig(name: rust2.std.Str): kotlin.Boolean
	fun stats(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonSnapshotConfig(track: moq.TrackProducer, config: moq.MuxJsonConfig, options: moq.MuxJsonOptions): moq.MuxJsonSnapshotJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonSnapshotJsonConfig(track: moq.TrackProducer, config: moq.HangCatalogJsonConfig, options: moq.MuxJsonOptions): moq.MuxJsonSnapshotJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonStreamConfig(track: moq.TrackProducer, config: moq.MuxJsonConfig): moq.MuxJsonStreamJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonStreamJsonConfig(track: moq.TrackProducer, config: moq.HangCatalogJsonConfig): moq.MuxJsonStreamJson
	@kotlin.jvm.Throws(ErrorException::class) fun consume(): moq.MuxCatalogHangConsumerExtra
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, config: moq.MuxCatalogConfigExtra): moq.MuxCatalogProducerExtra
	}
}
class MuxCatalogProducerExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxCatalogProducerExt
	fun trackInfo(priority: kotlin.Byte): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	@kotlin.jvm.Throws(MuxErrorException::class) fun mutate(f: (moq.HangCatalogExt) -> kotlin.Unit, timestamp: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(timestamp: moq.Timestamp): moq.MuxCatalogGuardExt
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
	fun isClaimedJsonConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedBinaryConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedVideoConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedAudioConfig(name: rust2.std.Str): kotlin.Boolean
	fun isClaimedTextConfig(name: rust2.std.Str): kotlin.Boolean
	fun stats(): kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.HangStatsRendition>>
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonSnapshotConfig(track: moq.TrackProducer, config: moq.MuxJsonConfig, options: moq.MuxJsonOptions): moq.MuxJsonSnapshotJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonSnapshotJsonConfig(track: moq.TrackProducer, config: moq.HangCatalogJsonConfig, options: moq.MuxJsonOptions): moq.MuxJsonSnapshotJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonStreamConfig(track: moq.TrackProducer, config: moq.MuxJsonConfig): moq.MuxJsonStreamJson
	@kotlin.jvm.Throws(MuxErrorException::class) fun jsonStreamJsonConfig(track: moq.TrackProducer, config: moq.HangCatalogJsonConfig): moq.MuxJsonStreamJson
	@kotlin.jvm.Throws(ErrorException::class) fun consume(): moq.MuxCatalogHangConsumerExt
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, config: moq.MuxCatalogConfigExt): moq.MuxCatalogProducerExt
	}
}
class MuxCatalogTimebase internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxCatalogTimebase
	@kotlin.jvm.JvmName("place-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun place(pts: moq.Timestamp, wall: moq.ClockWall)
	@kotlin.jvm.Throws(MuxErrorException::class) fun shift(pts: moq.Timestamp): moq.Timestamp
}
class MuxCatalogTimebaseExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxCatalogTimebaseExtra
	@kotlin.jvm.JvmName("place-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun place(pts: moq.Timestamp, wall: moq.ClockWall)
	@kotlin.jvm.Throws(MuxErrorException::class) fun shift(pts: moq.Timestamp): moq.Timestamp
}
class MuxCatalogTimebaseExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxCatalogTimebaseExt
	@kotlin.jvm.JvmName("place-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun place(pts: moq.Timestamp, wall: moq.ClockWall)
	@kotlin.jvm.Throws(MuxErrorException::class) fun shift(pts: moq.Timestamp): moq.Timestamp
}
class MuxCatalogReserved internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxCatalogReserved
	fun withInterval(interval: rust2.std.Duration?): moq.MuxCatalogReserved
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
class MuxCatalogReservedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxCatalogReservedExtra
	fun withInterval(interval: rust2.std.Duration?): moq.MuxCatalogReservedExtra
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
class MuxCatalogReservedExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxCatalogReservedExt
	fun withInterval(interval: rust2.std.Duration?): moq.MuxCatalogReservedExt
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
class MuxCatalogVideoHint internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxCatalogVideoHint
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val codecGet: moq.HangCatalogVideoCodec?
	fun codecSet(value: moq.HangCatalogVideoCodec?)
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
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	val framerateGet: kotlin.Double?
	fun framerateSet(value: kotlin.Double?)
	@get:kotlin.jvm.JvmName("getReorderGet") val reorderGet: kotlin.UByte?
	@kotlin.jvm.JvmName("reorderSet") fun reorderSet(value: kotlin.UByte?)
	val optimizeForLatencyGet: kotlin.Boolean?
	fun optimizeForLatencySet(value: kotlin.Boolean?)
	val jitterGet: rust2.std.Duration?
	fun jitterSet(value: rust2.std.Duration?)
	val delayGet: rust2.std.Duration?
	fun delaySet(value: rust2.std.Duration?)
	val containerGet: moq.HangCatalogContainer
	fun containerSet(value: moq.HangCatalogContainer)
	val preferenceGet: kotlin.Int
	fun preferenceSet(value: kotlin.Int)
	fun apply(config: moq.HangCatalogVideoConfig)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCatalogVideoHint
	}
}
class MuxContainerRead internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerRead
}
class MuxContainerConsumerHangWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("arrival") fun arrival(): moq.ClockInstant?
	@kotlin.jvm.JvmName("backlog") fun backlog(): moq.ClockInstant?
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerRead?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
	fun setDelay(delay: moq.MuxContainerDelay)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber, format: moq.MuxCatalogHangWire): moq.MuxContainerConsumerHangWire
	}
}
class MuxContainerConsumerCtsWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("arrival") fun arrival(): moq.ClockInstant?
	@kotlin.jvm.JvmName("backlog") fun backlog(): moq.ClockInstant?
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerRead?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
	fun setDelay(delay: moq.MuxContainerDelay)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber, format: moq.MuxContainerCtsWire): moq.MuxContainerConsumerCtsWire
	}
}
class MuxContainerConsumerFmp4Wire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("arrival") fun arrival(): moq.ClockInstant?
	@kotlin.jvm.JvmName("backlog") fun backlog(): moq.ClockInstant?
	@kotlin.jvm.Throws(MuxContainerFmp4ErrorException::class) suspend fun read(): moq.MuxContainerRead?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
	fun setDelay(delay: moq.MuxContainerDelay)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber, format: moq.MuxContainerFmp4Wire): moq.MuxContainerConsumerFmp4Wire
	}
}
class MuxContainerConsumerLegacyWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("arrival") fun arrival(): moq.ClockInstant?
	@kotlin.jvm.JvmName("backlog") fun backlog(): moq.ClockInstant?
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerRead?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
	fun setDelay(delay: moq.MuxContainerDelay)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber, format: moq.MuxContainerLegacyWire): moq.MuxContainerConsumerLegacyWire
	}
}
class MuxContainerConsumerLocWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("arrival") fun arrival(): moq.ClockInstant?
	@kotlin.jvm.JvmName("backlog") fun backlog(): moq.ClockInstant?
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerRead?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
	fun setDelay(delay: moq.MuxContainerDelay)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber, format: moq.MuxContainerLocWire): moq.MuxContainerConsumerLocWire
	}
}
class MuxContainerConsumerRawWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("arrival") fun arrival(): moq.ClockInstant?
	@kotlin.jvm.JvmName("backlog") fun backlog(): moq.ClockInstant?
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerRead?
	fun isSkipped(groups: moq.RangeU64): kotlin.Boolean
	fun setDelay(delay: moq.MuxContainerDelay)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber, format: moq.MuxContainerRawWire): moq.MuxContainerConsumerRawWire
	}
}
class MuxContainerGroupConsumerHangWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerFrame?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(group: moq.GroupConsumer, format: moq.MuxCatalogHangWire): moq.MuxContainerGroupConsumerHangWire
	}
}
class MuxContainerGroupConsumerCtsWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerFrame?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(group: moq.GroupConsumer, format: moq.MuxContainerCtsWire): moq.MuxContainerGroupConsumerCtsWire
	}
}
class MuxContainerGroupConsumerFmp4Wire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
	@kotlin.jvm.Throws(MuxContainerFmp4ErrorException::class) suspend fun read(): moq.MuxContainerFrame?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(group: moq.GroupConsumer, format: moq.MuxContainerFmp4Wire): moq.MuxContainerGroupConsumerFmp4Wire
	}
}
class MuxContainerGroupConsumerLegacyWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerFrame?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(group: moq.GroupConsumer, format: moq.MuxContainerLegacyWire): moq.MuxContainerGroupConsumerLegacyWire
	}
}
class MuxContainerGroupConsumerLocWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerFrame?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(group: moq.GroupConsumer, format: moq.MuxContainerLocWire): moq.MuxContainerGroupConsumerLocWire
	}
}
class MuxContainerGroupConsumerRawWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("start") fun start(): kotlin.ULong
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(): moq.MuxContainerFrame?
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
class MuxContainerFinishedHangWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedHangWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedHangWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedHangWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedHangWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedHangWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedCtsWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedCtsWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedCtsWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedCtsWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedCtsWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedCtsWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedFmp4WireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedFmp4WireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedFmp4WireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedFmp4WireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedFmp4WireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedFmp4Wire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedLegacyWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedLegacyWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedLegacyWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedLegacyWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedLegacyWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedLegacyWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedLocWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedLocWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedLocWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedLocWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedLocWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedLocWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedRawWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedRawWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedRawWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedRawWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedRawWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
	fun abort(err: moq.Error)
}
class MuxContainerFinishedRawWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun info(): moq.TrackInfo
	fun consume(): moq.TrackSubscriber
	fun estimate(): moq.MuxCatalogEstimate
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
	fun sameIdentity(other: moq.HangCatalogAudioConfig): kotlin.Boolean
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
	fun sameIdentity(other: moq.HangCatalogVideoConfig): kotlin.Boolean
}
class MuxContainerProducerHangWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogAudioConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerHangWireAudioConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerHangWireAudioConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedHangWireAudioConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerHangWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogBinaryConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerHangWireBinaryConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerHangWireBinaryConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedHangWireBinaryConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerHangWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogJsonConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerHangWireJsonConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerHangWireJsonConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedHangWireJsonConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerHangWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogTextConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerHangWireTextConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerHangWireTextConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedHangWireTextConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerHangWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogVideoConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerHangWireVideoConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerHangWireVideoConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedHangWireVideoConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerHangWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set()
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardUnit
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerHangWire
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerHangWire
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedHangWire
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackProducer, container: moq.MuxCatalogHangWire): moq.MuxContainerProducerHangWire
	}
}
class MuxContainerProducerCtsWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogAudioConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerCtsWireAudioConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerCtsWireAudioConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedCtsWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedCtsWireAudioConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerCtsWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogBinaryConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerCtsWireBinaryConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerCtsWireBinaryConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedCtsWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedCtsWireBinaryConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerCtsWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogJsonConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerCtsWireJsonConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerCtsWireJsonConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedCtsWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedCtsWireJsonConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerCtsWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogTextConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerCtsWireTextConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerCtsWireTextConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedCtsWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedCtsWireTextConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerCtsWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogVideoConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerCtsWireVideoConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerCtsWireVideoConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedCtsWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedCtsWireVideoConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerCtsWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set()
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardUnit
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerCtsWire
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerCtsWire
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedCtsWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedCtsWire
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackProducer, container: moq.MuxContainerCtsWire): moq.MuxContainerProducerCtsWire
	}
}
class MuxContainerProducerFmp4WireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogAudioConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerFmp4WireAudioConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerFmp4WireAudioConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedFmp4WireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedFmp4WireAudioConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerFmp4WireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogBinaryConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerFmp4WireBinaryConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerFmp4WireBinaryConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedFmp4WireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedFmp4WireBinaryConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerFmp4WireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogJsonConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerFmp4WireJsonConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerFmp4WireJsonConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedFmp4WireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedFmp4WireJsonConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerFmp4WireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogTextConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerFmp4WireTextConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerFmp4WireTextConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedFmp4WireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedFmp4WireTextConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerFmp4WireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogVideoConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerFmp4WireVideoConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerFmp4WireVideoConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedFmp4WireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedFmp4WireVideoConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerFmp4Wire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set()
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardUnit
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerFmp4Wire
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerFmp4Wire
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedFmp4Wire
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedFmp4Wire
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackProducer, container: moq.MuxContainerFmp4Wire): moq.MuxContainerProducerFmp4Wire
	}
}
class MuxContainerProducerLegacyWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogAudioConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLegacyWireAudioConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLegacyWireAudioConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLegacyWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLegacyWireAudioConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerLegacyWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogBinaryConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLegacyWireBinaryConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLegacyWireBinaryConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLegacyWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLegacyWireBinaryConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerLegacyWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogJsonConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLegacyWireJsonConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLegacyWireJsonConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLegacyWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLegacyWireJsonConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerLegacyWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogTextConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLegacyWireTextConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLegacyWireTextConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLegacyWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLegacyWireTextConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerLegacyWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogVideoConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLegacyWireVideoConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLegacyWireVideoConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLegacyWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLegacyWireVideoConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerLegacyWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set()
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardUnit
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLegacyWire
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLegacyWire
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLegacyWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLegacyWire
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackProducer, container: moq.MuxContainerLegacyWire): moq.MuxContainerProducerLegacyWire
	}
}
class MuxContainerProducerLocWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogAudioConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLocWireAudioConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLocWireAudioConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLocWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLocWireAudioConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerLocWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogBinaryConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLocWireBinaryConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLocWireBinaryConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLocWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLocWireBinaryConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerLocWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogJsonConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLocWireJsonConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLocWireJsonConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLocWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLocWireJsonConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerLocWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogTextConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLocWireTextConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLocWireTextConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLocWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLocWireTextConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerLocWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogVideoConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLocWireVideoConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLocWireVideoConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLocWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLocWireVideoConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerLocWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set()
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardUnit
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerLocWire
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerLocWire
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedLocWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedLocWire
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackProducer, container: moq.MuxContainerLocWire): moq.MuxContainerProducerLocWire
	}
}
class MuxContainerProducerRawWireAudioConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogAudioConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerRawWireAudioConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerRawWireAudioConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedRawWireAudioConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedRawWireAudioConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerRawWireBinaryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogBinaryConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerRawWireBinaryConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerRawWireBinaryConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedRawWireBinaryConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedRawWireBinaryConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerRawWireJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogJsonConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerRawWireJsonConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerRawWireJsonConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedRawWireJsonConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedRawWireJsonConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerRawWireTextConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogTextConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerRawWireTextConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerRawWireTextConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedRawWireTextConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedRawWireTextConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerRawWireVideoConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set(config: moq.HangCatalogVideoConfig)
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerRawWireVideoConfig
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerRawWireVideoConfig
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedRawWireVideoConfig
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedRawWireVideoConfig
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
}
class MuxContainerProducerRawWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun set()
	@kotlin.jvm.JvmName("setBitrate") @kotlin.jvm.Throws(MuxErrorException::class) fun setBitrate(bitrate: kotlin.ULong)
	@kotlin.jvm.Throws(MuxErrorException::class) fun modify(): moq.MuxContainerGuardUnit
	@kotlin.jvm.Throws(MuxErrorException::class) fun timestamp(hint: moq.Timestamp?): moq.Timestamp
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun estimate(): moq.MuxCatalogEstimate
	fun reorder(delay: rust2.std.Duration)
	fun history(until: moq.Timestamp)
	fun needsKeyframe(): kotlin.Boolean
	fun withBuffer(duration: rust2.std.Duration): moq.MuxContainerProducerRawWire
	fun withBandwidth(allocator: moq.BandwidthAllocator): moq.MuxContainerProducerRawWire
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	fun track(): moq.TrackProducer
	fun liveEdge(): moq.Timestamp?
	@kotlin.jvm.Throws(MuxErrorException::class) fun write(frame: moq.MuxContainerFrame)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedRawWire
	@kotlin.jvm.Throws(MuxErrorException::class) fun fail(err: moq.Error): moq.MuxContainerFinishedRawWire
	fun abort(err: moq.Error)
	fun consume(): moq.TrackSubscriber
	fun broadcast(): moq.BroadcastInfo
	fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(ErrorException::class) fun appendGroup(frame: moq.FrameFrame): moq.GroupProducer
	@kotlin.jvm.Throws(ErrorException::class) fun appendFrame(frame: moq.FrameInfo): moq.FrameProducer
	fun finished(): moq.TrackPosition?
	@kotlin.jvm.Throws(ErrorException::class) suspend fun closed()
	fun isClosed(): kotlin.Boolean
	fun largest(): moq.TrackPosition?
	fun isClone(other: moq.TrackProducer): kotlin.Boolean
	fun abortHandle(): moq.TrackAbortHandle
	fun subscribe(subscription: moq.TrackSubscription?): moq.TrackSubscriber
	fun subscription(): moq.TrackSubscription?
	fun requests(): moq.TrackRequests
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackProducer, container: moq.MuxContainerRawWire): moq.MuxContainerProducerRawWire
	}
}
class MuxFollowIdentities internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.BroadcastConsumer?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.BroadcastConsumer>
}
class MuxImportDemuxer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxImportContainerFinished
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReserved, init: moq.MuxImportContainerInit): moq.MuxImportDemuxer
	}
}
class MuxImportDemuxerExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxImportContainerFinishedExtra
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExtra, init: moq.MuxImportContainerInitExtra): moq.MuxImportDemuxerExtra
	}
}
class MuxImportDemuxerExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxImportContainerFinishedExt
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExt, init: moq.MuxImportContainerInitExt): moq.MuxImportDemuxerExt
	}
}
class MuxImportAudioInit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxImportAudioInit
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val formatGet: moq.MuxImportAudioFormat
	fun formatSet(value: moq.MuxImportAudioFormat)
	val dataGet: rust2.std.Bytes
	fun dataSet(value: rust2.std.Bytes)
	val labelGet: rust2.std.Str?
	fun labelSet(value: rust2.std.Str?)
	val containerGet: moq.HangCatalogContainer
	fun containerSet(value: moq.HangCatalogContainer)
	@get:kotlin.jvm.JvmName("getBitrateGet") val bitrateGet: kotlin.ULong?
	@kotlin.jvm.JvmName("bitrateSet") fun bitrateSet(value: kotlin.ULong?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(format: moq.MuxImportAudioFormat, data: rust2.std.Bytes): moq.MuxImportAudioInit
	}
}
class MuxImportContainerInit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxImportContainerInit
	val formatGet: moq.MuxImportContainerFormat
	fun formatSet(value: moq.MuxImportContainerFormat)
	val dataGet: rust2.std.Bytes
	fun dataSet(value: rust2.std.Bytes)
	val timebaseGet: moq.MuxCatalogTimebase?
	fun timebaseSet(value: moq.MuxCatalogTimebase?)
	fun withTimebase(timebase: moq.MuxCatalogTimebase?): moq.MuxImportContainerInit
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(format: moq.MuxImportContainerFormat, data: rust2.std.Bytes): moq.MuxImportContainerInit
	}
}
class MuxImportContainerInitExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxImportContainerInitExtra
	val formatGet: moq.MuxImportContainerFormat
	fun formatSet(value: moq.MuxImportContainerFormat)
	val dataGet: rust2.std.Bytes
	fun dataSet(value: rust2.std.Bytes)
	val timebaseGet: moq.MuxCatalogTimebaseExtra?
	fun timebaseSet(value: moq.MuxCatalogTimebaseExtra?)
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExtra?): moq.MuxImportContainerInitExtra
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(format: moq.MuxImportContainerFormat, data: rust2.std.Bytes): moq.MuxImportContainerInitExtra
	}
}
class MuxImportContainerInitExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxImportContainerInitExt
	val formatGet: moq.MuxImportContainerFormat
	fun formatSet(value: moq.MuxImportContainerFormat)
	val dataGet: rust2.std.Bytes
	fun dataSet(value: rust2.std.Bytes)
	val timebaseGet: moq.MuxCatalogTimebaseExt?
	fun timebaseSet(value: moq.MuxCatalogTimebaseExt?)
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExt?): moq.MuxImportContainerInitExt
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(format: moq.MuxImportContainerFormat, data: rust2.std.Bytes): moq.MuxImportContainerInitExt
	}
}
class MuxImportVideoInit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxImportVideoInit
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val formatGet: moq.MuxImportVideoFormat
	fun formatSet(value: moq.MuxImportVideoFormat)
	val dataGet: rust2.std.Bytes
	fun dataSet(value: rust2.std.Bytes)
	val labelGet: rust2.std.Str?
	fun labelSet(value: rust2.std.Str?)
	val hintGet: moq.MuxCatalogVideoHint
	fun hintSet(value: moq.MuxCatalogVideoHint)
	val priorityGet: kotlin.Byte
	fun prioritySet(value: kotlin.Byte)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(format: moq.MuxImportVideoFormat, data: rust2.std.Bytes): moq.MuxImportVideoInit
	}
}
class MuxImportTrack internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxImportTrackFinished
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
	fun demand(): moq.TrackDemand
	fun name(): rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun audioExtra(request: moq.TrackRequest, reserved: moq.MuxCatalogReservedExtra, init: moq.MuxImportAudioInit): moq.MuxImportTrack
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun audioExt(request: moq.TrackRequest, reserved: moq.MuxCatalogReservedExt, init: moq.MuxImportAudioInit): moq.MuxImportTrack
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun audioUnit(request: moq.TrackRequest, reserved: moq.MuxCatalogReserved, init: moq.MuxImportAudioInit): moq.MuxImportTrack
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun videoExtra(request: moq.TrackRequest, reserved: moq.MuxCatalogReservedExtra, init: moq.MuxImportVideoInit): moq.MuxImportTrack
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun videoExt(request: moq.TrackRequest, reserved: moq.MuxCatalogReservedExt, init: moq.MuxImportVideoInit): moq.MuxImportTrack
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun videoUnit(request: moq.TrackRequest, reserved: moq.MuxCatalogReserved, init: moq.MuxImportVideoInit): moq.MuxImportTrack
	}
}
class MuxImportTrackStream internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun initialize(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxImportTrackFinished
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	fun demand(): moq.TrackDemand
	fun name(): rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun videoExtra(request: moq.TrackRequest, reserved: moq.MuxCatalogReservedExtra, init: moq.MuxImportVideoInit): moq.MuxImportTrackStream
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun videoExt(request: moq.TrackRequest, reserved: moq.MuxCatalogReservedExt, init: moq.MuxImportVideoInit): moq.MuxImportTrackStream
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun videoUnit(request: moq.TrackRequest, reserved: moq.MuxCatalogReserved, init: moq.MuxImportVideoInit): moq.MuxImportTrackStream
	}
}
class MuxJsonSnapshotJson internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun consume(): moq.TrackSubscriber
	fun demand(): moq.TrackDemand
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun refresh()
	@kotlin.jvm.Throws(MuxErrorException::class) fun update(value: moq.Json, timestamp: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish()
	@kotlin.jvm.Throws(MuxErrorException::class) fun abort(err: moq.Error)
}
class MuxJsonStreamJson internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun consume(): moq.TrackSubscriber
	fun demand(): moq.TrackDemand
	@kotlin.jvm.Throws(MuxErrorException::class) fun append(value: moq.Json, timestamp: moq.Timestamp)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish()
	@kotlin.jvm.Throws(MuxErrorException::class) fun abort(err: moq.Error)
}
class MuxJsonConsumerJson internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun mode(): moq.HangCatalogMode
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedJson?
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun latest(): moq.MoqJsonTimedJson?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedJson>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) suspend fun fromTrack(track: moq.TrackConsumer, config: moq.HangCatalogJsonConfig): moq.MuxJsonConsumerJson
	}
}
class MuxJsonConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxJsonConfig
	val schemaGet: rust2.std.Str?
	fun schemaSet(value: rust2.std.Str?)
	fun withSchema(schema: rust2.std.Str): moq.MuxJsonConfig
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxJsonConfig
	}
}
class MuxJsonOptions internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxJsonOptions
	val deltasGet: kotlin.Boolean
	fun deltasSet(value: kotlin.Boolean)
	fun withDeltas(deltas: kotlin.Boolean): moq.MuxJsonOptions
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxJsonOptions
	}
}
class MuxRateGrant internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun assume(target: moq.MuxRateTarget)
	fun policy(): moq.MuxRatePolicy
	fun setPolicy(policy: moq.MuxRatePolicy)
	@kotlin.jvm.Throws(ErrorException::class) suspend fun next(): moq.MuxRateTarget
	fun failed()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(grant: moq.BandwidthConsumer, policy: moq.MuxRatePolicy): moq.MuxRateGrant
	}
}
class MuxRatePolicy internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxRatePolicy
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getMaxGet-kotlin") val maxGet: moq.BandwidthRate
	@kotlin.jvm.JvmName("maxSet-kotlin") fun maxSet(value: moq.BandwidthRate)
	@get:kotlin.jvm.JvmName("getMinGet-kotlin") val minGet: moq.BandwidthRate
	@kotlin.jvm.JvmName("minSet-kotlin") fun minSet(value: moq.BandwidthRate)
	@get:kotlin.jvm.JvmName("getLowerGet") val lowerGet: moq.BandwidthRate?
	@kotlin.jvm.JvmName("lowerSet") fun lowerSet(value: moq.BandwidthRate?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_-kotlin") fun new(max: moq.BandwidthRate): moq.MuxRatePolicy
	}
}
class MuxRateControl internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxRateControl
	fun target(): moq.MuxRateTarget
	fun setProbed(probed: kotlin.Boolean)
	@kotlin.jvm.JvmName("update-kotlin") fun update(estimate: moq.BandwidthRate?, now: moq.ClockInstant): moq.MuxRateTarget?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(policy: moq.MuxRatePolicy): moq.MuxRateControl
	}
}
class MuxSelectBroadcast internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxSelectBroadcast
	fun video(video: moq.MuxSelectVideo): moq.MuxSelectBroadcast
	fun audio(audio: moq.MuxSelectAudio): moq.MuxSelectBroadcast
	fun hasVideo(): kotlin.Boolean
	fun hasAudio(): kotlin.Boolean
	fun retainExtra(catalog: moq.HangCatalog_Extra)
	fun retainExt(catalog: moq.HangCatalogExt)
	fun retainUnit(catalog: moq.HangCatalog)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxSelectBroadcast
	}
}
class MuxSelectVideo internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxSelectVideo
	fun name(name: rust2.std.Str): moq.MuxSelectVideo
	fun codec(codec: moq.HangCatalogVideoCodecKind): moq.MuxSelectVideo
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxSelectVideo
	}
}
class MuxSelectAudio internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxSelectAudio
	fun name(name: rust2.std.Str): moq.MuxSelectAudio
	fun codec(codec: moq.HangCatalogAudioCodecKind): moq.MuxSelectAudio
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxSelectAudio
	}
}
class MuxSyncTrack internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("received-kotlin") fun received(timestamp: moq.Timestamp, now: moq.ClockInstant): kotlin.Boolean
	fun reset()
	fun setTarget(target: rust2.std.Duration): kotlin.Boolean
	suspend fun delayChanged(seen: rust2.std.Duration): rust2.std.Duration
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
class MuxSyncProducer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxSyncProducer
	fun reset(delay: rust2.std.Duration): moq.MuxSyncProducer
	fun consume(): moq.MuxSyncConsumer
	fun track(kind: moq.MuxContainerKind): moq.MuxSyncTrack
	@kotlin.jvm.JvmName("due") fun due(timestamp: moq.Timestamp): moq.ClockInstant?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(delay: rust2.std.Duration): moq.MuxSyncProducer
	}
}
class MuxSyncConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MuxSyncConsumer
	fun delay(): rust2.std.Duration
	@kotlin.jvm.JvmName("due") fun due(timestamp: moq.Timestamp): moq.ClockInstant?
	@kotlin.jvm.JvmName("position-kotlin") fun position(at: moq.ClockInstant): rust2.std.Duration?
	fun schedule(): moq.MuxSyncSchedule
	suspend fun changed(seen: moq.MuxSyncSchedule): moq.MuxSyncSchedule
	@kotlin.jvm.JvmName("present-kotlin") fun present(timestamps: kotlin.collections.List<moq.Timestamp>, now: moq.ClockInstant): rust2.std.USize?
}
class TokioTlsError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
class TokioTlsIdentity internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioTlsIdentity
	fun fingerprint(): rust2.std.Str
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(TokioTlsErrorException::class) fun generate(hostnames: kotlin.collections.List<rust2.std.Str>): moq.TokioTlsIdentity
	}
}
class TokioTlsConnect internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioTlsConnect
	val rootGet: kotlin.collections.List<rust2.std.PathBuf>
	fun rootSet(value: kotlin.collections.List<rust2.std.PathBuf>)
	val systemRootsGet: kotlin.Boolean?
	fun systemRootsSet(value: kotlin.Boolean?)
	val fingerprintGet: kotlin.collections.List<rust2.std.Str>
	fun fingerprintSet(value: kotlin.collections.List<rust2.std.Str>)
	val identityGet: moq.TokioTlsIdentity?
	fun identitySet(value: moq.TokioTlsIdentity?)
	val certGet: rust2.std.PathBuf?
	fun certSet(value: rust2.std.PathBuf?)
	val keyGet: rust2.std.PathBuf?
	fun keySet(value: rust2.std.PathBuf?)
	val insecureGet: kotlin.Boolean?
	fun insecureSet(value: kotlin.Boolean?)
	val hostNameGet: rust2.std.Str?
	fun hostNameSet(value: rust2.std.Str?)
	fun deprecated(): moq.MoqTokioCliDeprecated
	@kotlin.jvm.Throws(TokioTlsErrorException::class) fun build(): moq.RustlsClientConfig
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioTlsConnect
	}
}
class TokioTlsListen internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioTlsListen
	val certGet: kotlin.collections.List<rust2.std.PathBuf>
	fun certSet(value: kotlin.collections.List<rust2.std.PathBuf>)
	val keyGet: kotlin.collections.List<rust2.std.PathBuf>
	fun keySet(value: kotlin.collections.List<rust2.std.PathBuf>)
	val generateGet: kotlin.collections.List<rust2.std.Str>
	fun generateSet(value: kotlin.collections.List<rust2.std.Str>)
	val identityGet: moq.TokioTlsIdentity?
	fun identitySet(value: moq.TokioTlsIdentity?)
	val requireGet: kotlin.Boolean
	fun requireSet(value: kotlin.Boolean)
	val rootGet: kotlin.collections.List<rust2.std.PathBuf>
	fun rootSet(value: kotlin.collections.List<rust2.std.PathBuf>)
	@kotlin.jvm.Throws(TokioTlsErrorException::class) fun load(): moq.TokioTlsServe
	fun deprecated(): moq.MoqTokioCliDeprecated
	@kotlin.jvm.Throws(TokioTlsErrorException::class) fun loadRoots(): moq.RustlsRootCertStore
	@kotlin.jvm.Throws(TokioTlsErrorException::class) fun serverConfig(alpn: kotlin.collections.List<rust2.std.Bytes>): moq.RustlsServerConfig
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioTlsListen
	}
}
class TokioTlsServe internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioTlsServe
	fun certificates(): moq.TokioTlsCertificates
	@kotlin.jvm.Throws(TokioTlsErrorException::class) fun config(alpn: kotlin.collections.List<rust2.std.Bytes>): moq.RustlsServerConfig
	fun peer(chain: kotlin.collections.List<moq.RustlsPkiTypesCertificateDer>): moq.TokioTlsPeerIdentity
}
class TokioTlsPeerIdentity internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioTlsPeerIdentity
	fun chain(): kotlin.collections.List<moq.RustlsPkiTypesCertificateDer>
	fun fingerprint(): rust2.std.Str?
	fun name(): rust2.std.Str?
	@kotlin.jvm.Throws(TokioTlsErrorException::class) fun lineage(): kotlin.collections.List<rust2.std.Str>
	fun issuer(): rust2.std.Str?
	@kotlin.jvm.JvmName("expiry") fun expiry(): moq.ClockWall?
}
class TokioTlsCertificates internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioTlsCertificates
	fun fingerprints(): kotlin.collections.List<rust2.std.Str>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(TokioTlsErrorException::class) fun fromPem(chain: rust2.std.Bytes): moq.TokioTlsCertificates
	}
}
class TokioTlsKeyLog internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(TokioTlsErrorException::class) fun open(path: rust2.std.PathBuf): moq.TokioTlsKeyLog
	}
}
class TokioClientConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioClientConfig
	val connectGet: moq.TokioConnectConfig
	fun connectSet(value: moq.TokioConnectConfig)
	val quicGet: moq.TokioQuicConfig
	fun quicSet(value: moq.TokioQuicConfig)
	@kotlin.jvm.Throws(TokioErrorException::class) fun init(): moq.TokioClient
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioClientConfig
	}
}
class TokioConnectConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioConnectConfig
	val urlGet: moq.Url?
	fun urlSet(value: moq.Url?)
	val tokensGet: kotlin.collections.List<moq.AuthToken>
	fun tokensSet(value: kotlin.collections.List<moq.AuthToken>)
	val bindGet: rust2.std.SocketAddr?
	fun bindSet(value: rust2.std.SocketAddr?)
	val raceGet: moq.TokioDuration?
	fun raceSet(value: moq.TokioDuration?)
	val resolutionDelayGet: moq.TokioDuration?
	fun resolutionDelaySet(value: moq.TokioDuration?)
	val timeoutGet: moq.MoqTokioCliBound?
	fun timeoutSet(value: moq.MoqTokioCliBound?)
	val versionGet: kotlin.collections.List<moq.Version>
	fun versionSet(value: kotlin.collections.List<moq.Version>)
	val implementationGet: rust2.std.Str?
	fun implementationSet(value: rust2.std.Str?)
	val tlsGet: moq.TokioTlsConnect
	fun tlsSet(value: moq.TokioTlsConnect)
	val backoffGet: moq.TokioBackoff
	fun backoffSet(value: moq.TokioBackoff)
	val goawayGet: moq.MoqTokioConnectionHandover
	fun goawaySet(value: moq.MoqTokioConnectionHandover)
	val websocketGet: moq.MoqTokioWebsocketConfig
	fun websocketSet(value: moq.MoqTokioWebsocketConfig)
	fun deprecated(): moq.MoqTokioCliDeprecated
	@kotlin.jvm.Throws(TokioErrorException::class) fun init(quic: moq.TokioQuicConfig): moq.TokioClient
	fun versions(): moq.Versions
	fun resolve(): moq.MoqTokioConnectResolved
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioConnectConfig
	}
}
class TokioConnectionMonitor internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.TokioConnectionMonitor
	fun state(): moq.MoqTokioConnectionObservation
	@kotlin.jvm.JvmName("stateChanged") @kotlin.jvm.Throws(TokioErrorException::class) suspend fun stateChanged(after: kotlin.ULong): moq.MoqTokioConnectionObservation
	fun presence(): moq.StatsPresence
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun pollPresence(): moq.StatsPresence
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun presenceChanged(): moq.StatsPresence
	fun stats(): moq.SessionStats?
	fun failure(): moq.TokioError?
	fun snapshot(): moq.MoqTokioConnectionSnapshot?
}
class TokioListenConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioListenConfig
	val bindGet: moq.TokioListenBind?
	fun bindSet(value: moq.TokioListenBind?)
	val tcpGet: moq.MoqTokioTcpConfig
	fun tcpSet(value: moq.MoqTokioTcpConfig)
	val unixGet: moq.MoqTokioUnixConfig
	fun unixSet(value: moq.MoqTokioUnixConfig)
	val versionGet: kotlin.collections.List<moq.Version>
	fun versionSet(value: kotlin.collections.List<moq.Version>)
	val implementationGet: rust2.std.Str?
	fun implementationSet(value: rust2.std.Str?)
	val timeoutGet: moq.MoqTokioCliBound?
	fun timeoutSet(value: moq.MoqTokioCliBound?)
	val tlsGet: moq.TokioTlsListen
	fun tlsSet(value: moq.TokioTlsListen)
	@get:kotlin.jvm.JvmName("getPreferredV4Get") val preferredV4Get: rust2.std.SocketAddrV4?
	@kotlin.jvm.JvmName("preferredV4Set") fun preferredV4Set(value: rust2.std.SocketAddrV4?)
	val preferredV6Get: rust2.std.SocketAddrV6?
	fun preferredV6Set(value: rust2.std.SocketAddrV6?)
	val lbGet: moq.MoqTokioListenLoadBalancer
	fun lbSet(value: moq.MoqTokioListenLoadBalancer)
	val resetGet: moq.MoqTokioListenReset
	fun resetSet(value: moq.MoqTokioListenReset)
	fun deprecated(): moq.MoqTokioCliDeprecated
	@kotlin.jvm.Throws(TokioErrorException::class) fun resolvedTimeout(): rust2.std.Duration?
	@kotlin.jvm.Throws(TokioErrorException::class) fun resolve(): moq.MoqTokioListenResolved
	@kotlin.jvm.Throws(TokioErrorException::class) fun init(quic: moq.TokioQuicConfig): moq.TokioServer
	@kotlin.jvm.Throws(TokioErrorException::class) fun initStreams(): moq.TokioServer
	fun versions(): moq.Versions
	@kotlin.jvm.Throws(TokioErrorException::class) fun server(): moq.Server
	fun hasExplicitBind(): kotlin.Boolean
	fun servesQuic(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioListenConfig
	}
}
class TokioQuicConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TokioQuicConfig
	@get:kotlin.jvm.JvmName("getMaxStreamsGet") val maxStreamsGet: kotlin.ULong?
	@kotlin.jvm.JvmName("maxStreamsSet") fun maxStreamsSet(value: kotlin.ULong?)
	val gsoGet: kotlin.Boolean?
	fun gsoSet(value: kotlin.Boolean?)
	val idleTimeoutGet: moq.MoqTokioCliBound?
	fun idleTimeoutSet(value: moq.MoqTokioCliBound?)
	val pingIntervalGet: moq.TokioDuration?
	fun pingIntervalSet(value: moq.TokioDuration?)
	val mtuDiscoveryGet: kotlin.Boolean?
	fun mtuDiscoverySet(value: kotlin.Boolean?)
	val congestionControlGet: moq.MoqTokioQuicCongestionControl?
	fun congestionControlSet(value: moq.MoqTokioQuicCongestionControl?)
	@get:kotlin.jvm.JvmName("getReceiveWindowGet") val receiveWindowGet: kotlin.ULong?
	@kotlin.jvm.JvmName("receiveWindowSet") fun receiveWindowSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getStreamReceiveWindowGet") val streamReceiveWindowGet: kotlin.ULong?
	@kotlin.jvm.JvmName("streamReceiveWindowSet") fun streamReceiveWindowSet(value: kotlin.ULong?)
	@get:kotlin.jvm.JvmName("getSendWindowGet") val sendWindowGet: kotlin.ULong?
	@kotlin.jvm.JvmName("sendWindowSet") fun sendWindowSet(value: kotlin.ULong?)
	val qlogGet: rust2.std.PathBuf?
	fun qlogSet(value: rust2.std.PathBuf?)
	val keylogGet: rust2.std.PathBuf?
	fun keylogSet(value: rust2.std.PathBuf?)
	fun deprecated(): moq.MoqTokioCliDeprecated
	@kotlin.jvm.Throws(TokioErrorException::class) fun validate()
	fun resolve(): moq.MoqTokioQuicResolved
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioQuicConfig
	}
}
class TokioServerConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	val tlsGet: moq.TokioTlsServe?
	fun tlsSet(value: moq.TokioTlsServe?)
	val admissionGet: moq.KuicSockAdmissionAdmission
	fun admissionSet(value: moq.KuicSockAdmissionAdmission)
	val listenGet: moq.TokioListenConfig
	fun listenSet(value: moq.TokioListenConfig)
	val quicGet: moq.TokioQuicConfig
	fun quicSet(value: moq.TokioQuicConfig)
	val websocketGet: moq.MoqTokioWebsocketListener?
	fun websocketSet(value: moq.MoqTokioWebsocketListener?)
	val publisherGet: moq.OriginConsumer?
	fun publisherSet(value: moq.OriginConsumer?)
	val subscriberGet: moq.OriginProducer?
	fun subscriberSet(value: moq.OriginProducer?)
	val statsGet: moq.StatsSession
	fun statsSet(value: moq.StatsSession)
	val demuxGet: moq.MoqTokioQuicDemuxDemux
	fun demuxSet(value: moq.MoqTokioQuicDemuxDemux)
	val streamsGet: moq.MoqTokioServerStreams
	fun streamsSet(value: moq.MoqTokioServerStreams)
	@kotlin.jvm.Throws(TokioErrorException::class) fun init(): moq.TokioServer
	@kotlin.jvm.Throws(TokioErrorException::class) fun initStreams(): moq.TokioServer
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TokioServerConfig
	}
}
class TokioServerListener internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun accept(): moq.TokioServerRequest
	suspend fun close_()
	suspend fun closeStreams()
	fun localAddr(): rust2.std.SocketAddr?
	fun websocketLocalAddr(): rust2.std.SocketAddr?
	fun tcpLocalAddr(): rust2.std.SocketAddr?
	fun certificates(): moq.TokioTlsCertificates
	fun acceptHealth(): kotlin.collections.List<moq.MoqTokioAcceptHealth>
}
class TokioServerRequest internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun reject(code: moq.SessionError)
	fun withPublisherProducer(publish: moq.OriginProducer): moq.TokioServerRequest
	fun withPublisherConsumer(publish: moq.OriginConsumer): moq.TokioServerRequest
	fun withSubscriber(subscribe: moq.OriginProducer): moq.TokioServerRequest
	@kotlin.jvm.JvmName("withPeerNode-kotlin") fun withPeerNode(node: rust2.std.NonZeroU64): moq.TokioServerRequest
	fun withStats(stats: moq.StatsSession): moq.TokioServerRequest
	fun withLimits(limits: moq.SessionLimits): moq.TokioServerRequest
	fun quicLimits(): moq.MoqTokioServerQuicLimits?
	@kotlin.jvm.Throws(StringException::class) fun withQuicLimits(limits: moq.KuicLimits): moq.TokioServerRequest
	suspend fun expired()
	@kotlin.jvm.Throws(TokioErrorException::class) suspend fun ok(): moq.Session
	fun transport(): moq.TokioTransport
	fun url(): moq.Url?
	fun authority(): rust2.std.Str?
	fun path(): rust2.std.Str
	fun query(): rust2.std.Str?
	fun remoteAddr(): rust2.std.SocketAddr?
	fun localAddr(): rust2.std.SocketAddr?
	fun serverName(): rust2.std.Str?
	fun alpn(): rust2.std.Str?
	fun role(): moq.SetupRole?
	fun auth(): moq.AuthHandle
	fun requests(): moq.AuthRequests
	@kotlin.jvm.JvmName("peerNode") fun peerNode(): rust2.std.NonZeroU64?
	fun peerImplementation(): rust2.std.Str?
	fun token(): moq.SetupToken?
	fun peerIdentity(): moq.TokioTlsPeerIdentity?
}
class TransportMemoryConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.TransportMemoryConfig
	@get:kotlin.jvm.JvmName("getStreamBufferGet-kotlin") val streamBufferGet: rust2.std.USize
	@kotlin.jvm.JvmName("streamBufferSet-kotlin") fun streamBufferSet(value: rust2.std.USize)
	val protocolGet: rust2.std.Str?
	fun protocolSet(value: rust2.std.Str?)
	@get:kotlin.jvm.JvmName("getMaxConcurrentUniStreamsGet") val maxConcurrentUniStreamsGet: rust2.std.USize?
	@kotlin.jvm.JvmName("maxConcurrentUniStreamsSet") fun maxConcurrentUniStreamsSet(value: rust2.std.USize?)
	@get:kotlin.jvm.JvmName("getMaxConcurrentBiStreamsGet") val maxConcurrentBiStreamsGet: rust2.std.USize?
	@kotlin.jvm.JvmName("maxConcurrentBiStreamsSet") fun maxConcurrentBiStreamsSet(value: rust2.std.USize?)
	val latencyGet: rust2.std.Duration
	fun latencySet(value: rust2.std.Duration)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.TransportMemoryConfig
	}
}
class TransportMemorySession internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.TransportMemorySession
	fun closer(): moq.TransportMemoryCloser
}
class TransportMemoryCloser internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.TransportMemoryCloser
	@kotlin.jvm.JvmName("close_") fun close_(code: kotlin.UInt, reason: rust2.std.Str)
	fun isClosed(): kotlin.Boolean
}
class MuxCatalogHangConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedCatalog?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedCatalog>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackConsumer): moq.MuxCatalogHangConsumer
	}
}
class MuxCatalogHangConsumerExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedCatalogExtra?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedCatalogExtra>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackConsumer): moq.MuxCatalogHangConsumerExtra
	}
}
class MuxCatalogHangConsumerExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun info(): moq.TrackInfo
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedCatalogExt?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedCatalogExt>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackConsumer): moq.MuxCatalogHangConsumerExt
	}
}
class MuxCatalogHangWire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic fun legacy(kind: moq.MuxContainerKind): moq.MuxCatalogHangWire
		@kotlin.jvm.JvmStatic fun cmaf(wire: moq.MuxContainerFmp4Wire): moq.MuxCatalogHangWire
		@kotlin.jvm.JvmStatic fun loc(kind: moq.MuxContainerKind): moq.MuxCatalogHangWire
		@kotlin.jvm.JvmStatic fun raw(kind: moq.MuxContainerKind): moq.MuxCatalogHangWire
		@kotlin.jvm.JvmStatic fun cts(kind: moq.MuxContainerKind): moq.MuxCatalogHangWire
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(container: moq.HangCatalogContainer, kind: moq.MuxContainerKind): moq.MuxCatalogHangWire
	}
}
class MuxCatalogMsfConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedCatalog?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedCatalog>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber): moq.MuxCatalogMsfConsumer
	}
}
class MuxCatalogMsfConsumerExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedCatalogExtra?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedCatalogExtra>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber): moq.MuxCatalogMsfConsumerExtra
	}
}
class MuxCatalogMsfConsumerExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MoqJsonTimedCatalogExt?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MoqJsonTimedCatalogExt>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: moq.TrackSubscriber): moq.MuxCatalogMsfConsumerExt
	}
}
class MuxCodecAacConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@get:kotlin.jvm.JvmName("getProfileGet") val profileGet: kotlin.UByte
	@kotlin.jvm.JvmName("profileSet") fun profileSet(value: kotlin.UByte)
	@get:kotlin.jvm.JvmName("getSampleRateGet") val sampleRateGet: kotlin.UInt
	@kotlin.jvm.JvmName("sampleRateSet") fun sampleRateSet(value: kotlin.UInt)
	@get:kotlin.jvm.JvmName("getChannelCountGet") val channelCountGet: kotlin.UInt
	@kotlin.jvm.JvmName("channelCountSet") fun channelCountSet(value: kotlin.UInt)
	@kotlin.jvm.Throws(MuxCodecAacErrorException::class) fun encode(): rust2.std.Bytes
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(profile: kotlin.UByte, sampleRate: kotlin.UInt, channelCount: kotlin.UInt): moq.MuxCodecAacConfig
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxCodecAacErrorException::class) fun parse(buf: rust2.std.Mut<rust2.std.Bytes>): moq.MuxCodecAacConfig
	}
}
class MuxCodecAacError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.MuxCodecAacError
}
class MuxCodecAacImport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireAudioConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, config: moq.HangCatalogAudioConfig): moq.MuxCodecAacImport
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, config: moq.HangCatalogAudioConfig): moq.MuxCodecAacImport
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, config: moq.HangCatalogAudioConfig): moq.MuxCodecAacImport
	}
}
class MuxCodecAnnexbError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.MuxCodecAnnexbError
}
class MuxCodecAv1Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun initialize(buf: rust2.std.Bytes)
	fun demand(): moq.TrackDemand
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireVideoConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frames: kotlin.collections.List<moq.MuxContainerFrame>)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, hint: moq.MuxCatalogVideoHint): moq.MuxCodecAv1Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, hint: moq.MuxCatalogVideoHint): moq.MuxCodecAv1Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, hint: moq.MuxCatalogVideoHint): moq.MuxCodecAv1Import
	}
}
class MuxCodecAv1Split internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes, pts: moq.Timestamp?): kotlin.collections.List<moq.MuxContainerFrame>
	@kotlin.jvm.Throws(MuxErrorException::class) fun flush(pts: moq.Timestamp?): kotlin.collections.List<moq.MuxContainerFrame>
	fun reset()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCodecAv1Split
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.MuxCodecAv1Split
	}
}
class MuxCodecFlacImport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun demand(): moq.TrackDemand
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireAudioConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, config: moq.HangCatalogAudioConfig): moq.MuxCodecFlacImport
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, config: moq.HangCatalogAudioConfig): moq.MuxCodecFlacImport
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, config: moq.HangCatalogAudioConfig): moq.MuxCodecFlacImport
	}
}
class MuxCodecH264Avc1 internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun avcc(): rust2.std.Bytes?
	@kotlin.jvm.Throws(MuxCodecH264ErrorException::class) fun transform(payload: rust2.std.Bytes): rust2.std.Bytes?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCodecH264Avc1
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.MuxCodecH264Avc1
	}
}
class MuxCodecH264Error internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.MuxCodecH264Error
}
class MuxCodecH264Avcc internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxCodecH264Avcc
	@get:kotlin.jvm.JvmName("getProfileGet") val profileGet: kotlin.UByte
	@kotlin.jvm.JvmName("profileSet") fun profileSet(value: kotlin.UByte)
	@get:kotlin.jvm.JvmName("getConstraintsGet") val constraintsGet: kotlin.UByte
	@kotlin.jvm.JvmName("constraintsSet") fun constraintsSet(value: kotlin.UByte)
	@get:kotlin.jvm.JvmName("getLevelGet") val levelGet: kotlin.UByte
	@kotlin.jvm.JvmName("levelSet") fun levelSet(value: kotlin.UByte)
	@get:kotlin.jvm.JvmName("getLengthSizeGet-kotlin") val lengthSizeGet: rust2.std.USize
	@kotlin.jvm.JvmName("lengthSizeSet-kotlin") fun lengthSizeSet(value: rust2.std.USize)
	val spsGet: kotlin.collections.List<rust2.std.Bytes>
	fun spsSet(value: kotlin.collections.List<rust2.std.Bytes>)
	val ppsGet: kotlin.collections.List<rust2.std.Bytes>
	fun ppsSet(value: kotlin.collections.List<rust2.std.Bytes>)
	@get:kotlin.jvm.JvmName("getCodedWidthGet") val codedWidthGet: kotlin.UInt?
	@kotlin.jvm.JvmName("codedWidthSet") fun codedWidthSet(value: kotlin.UInt?)
	@get:kotlin.jvm.JvmName("getCodedHeightGet") val codedHeightGet: kotlin.UInt?
	@kotlin.jvm.JvmName("codedHeightSet") fun codedHeightSet(value: kotlin.UInt?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxCodecH264ErrorException::class) fun parse(avcc: rust2.std.Bytes): moq.MuxCodecH264Avcc
	}
}
class MuxCodecH264Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun initialize(buf: rust2.std.Bytes)
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun track(): moq.TrackProducer
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireVideoConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.Throws(MuxErrorException::class) fun observeReorder(reorder: rust2.std.Duration)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frames: kotlin.collections.List<moq.MuxContainerFrame>)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, hint: moq.MuxCatalogVideoHint): moq.MuxCodecH264Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, hint: moq.MuxCatalogVideoHint): moq.MuxCodecH264Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, hint: moq.MuxCatalogVideoHint): moq.MuxCodecH264Import
	}
}
class MuxCodecH264Split internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes, pts: moq.Timestamp?): kotlin.collections.List<moq.MuxContainerFrame>
	@kotlin.jvm.Throws(MuxErrorException::class) fun flush(pts: moq.Timestamp?): kotlin.collections.List<moq.MuxContainerFrame>
	fun reset()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCodecH264Split
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.MuxCodecH264Split
	}
}
class MuxCodecH265Hvc1 internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun hvcc(): rust2.std.Bytes?
	@kotlin.jvm.Throws(MuxCodecH265ErrorException::class) fun transform(payload: rust2.std.Bytes): rust2.std.Bytes?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCodecH265Hvc1
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.MuxCodecH265Hvc1
	}
}
class MuxCodecH265Error internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.MuxCodecH265Error
}
class MuxCodecH265Hvcc internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxCodecH265Hvcc
	@get:kotlin.jvm.JvmName("getLengthSizeGet-kotlin") val lengthSizeGet: rust2.std.USize
	@kotlin.jvm.JvmName("lengthSizeSet-kotlin") fun lengthSizeSet(value: rust2.std.USize)
	val vpsGet: kotlin.collections.List<rust2.std.Bytes>
	fun vpsSet(value: kotlin.collections.List<rust2.std.Bytes>)
	val spsGet: kotlin.collections.List<rust2.std.Bytes>
	fun spsSet(value: kotlin.collections.List<rust2.std.Bytes>)
	val ppsGet: kotlin.collections.List<rust2.std.Bytes>
	fun ppsSet(value: kotlin.collections.List<rust2.std.Bytes>)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxCodecH265ErrorException::class) fun parse(hvcc: rust2.std.Bytes): moq.MuxCodecH265Hvcc
	}
}
class MuxCodecH265Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun initialize(buf: rust2.std.Bytes)
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	fun track(): moq.TrackProducer
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireVideoConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
	@kotlin.jvm.JvmName("reportSkipped") fun reportSkipped(frames: kotlin.ULong)
	@kotlin.jvm.JvmName("reportBitrate-kotlin") fun reportBitrate(bitrate: moq.BandwidthRate)
	@kotlin.jvm.Throws(MuxErrorException::class) fun observeReorder(reorder: rust2.std.Duration)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frames: kotlin.collections.List<moq.MuxContainerFrame>)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, hint: moq.MuxCatalogVideoHint): moq.MuxCodecH265Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, hint: moq.MuxCatalogVideoHint): moq.MuxCodecH265Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, hint: moq.MuxCatalogVideoHint): moq.MuxCodecH265Import
	}
}
class MuxCodecH265Split internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes, pts: moq.Timestamp?): kotlin.collections.List<moq.MuxContainerFrame>
	@kotlin.jvm.Throws(MuxErrorException::class) fun flush(pts: moq.Timestamp?): kotlin.collections.List<moq.MuxContainerFrame>
	fun reset()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxCodecH265Split
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(): moq.MuxCodecH265Split
	}
}
class MuxCodecMp3Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun demand(): moq.TrackDemand
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireAudioConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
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
class MuxCodecOpusImport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
	fun demand(): moq.TrackDemand
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireAudioConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, config: moq.HangCatalogAudioConfig): moq.MuxCodecOpusImport
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, config: moq.HangCatalogAudioConfig): moq.MuxCodecOpusImport
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, config: moq.HangCatalogAudioConfig): moq.MuxCodecOpusImport
	}
}
class MuxCodecVp8Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun initialize(buf: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	fun demand(): moq.TrackDemand
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireVideoConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, hint: moq.MuxCatalogVideoHint): moq.MuxCodecVp8Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, hint: moq.MuxCatalogVideoHint): moq.MuxCodecVp8Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, hint: moq.MuxCatalogVideoHint): moq.MuxCodecVp8Import
	}
}
class MuxCodecVp9Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun initialize(buf: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(frame: rust2.std.Bytes, pts: moq.Timestamp?)
	fun demand(): moq.TrackDemand
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFinishedHangWireVideoConfig
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut(end: moq.Timestamp?)
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	@kotlin.jvm.Throws(MuxErrorException::class) fun setEnabled(enabled: kotlin.Boolean)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExtra(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExtra, hint: moq.MuxCatalogVideoHint): moq.MuxCodecVp9Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newExt(track: moq.TrackProducer, reserved: moq.MuxCatalogReservedExt, hint: moq.MuxCatalogVideoHint): moq.MuxCodecVp9Import
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun newUnit(track: moq.TrackProducer, reserved: moq.MuxCatalogReserved, hint: moq.MuxCatalogVideoHint): moq.MuxCodecVp9Import
	}
}
class MuxContainerFlvImport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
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
class MuxContainerFlvImportExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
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
class MuxContainerFlvImportExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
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
class MuxContainerFlvFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxContainerFlvFinishedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxContainerFlvFinishedExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxContainerFmp4Wire internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxContainerFmp4ErrorException::class) fun fromInit(initData: rust2.std.Bytes): moq.MuxContainerFmp4Wire
	}
}
class MuxContainerFmp4Error internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerFmp4Error
}
class MuxContainerFmp4Import internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut()
	fun withTimebase(timebase: moq.MuxCatalogTimebase): moq.MuxContainerFmp4Import
	fun withSelect(select: moq.MuxSelectBroadcast): moq.MuxContainerFmp4Import
	fun withCmaf(cmaf: kotlin.Boolean): moq.MuxContainerFmp4Import
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFmp4Finished
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun rejoin()
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReserved): moq.MuxContainerFmp4Import
	}
}
class MuxContainerFmp4ImportExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExtra): moq.MuxContainerFmp4ImportExtra
	fun withSelect(select: moq.MuxSelectBroadcast): moq.MuxContainerFmp4ImportExtra
	fun withCmaf(cmaf: kotlin.Boolean): moq.MuxContainerFmp4ImportExtra
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFmp4FinishedExtra
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun rejoin()
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExtra): moq.MuxContainerFmp4ImportExtra
	}
}
class MuxContainerFmp4ImportExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxErrorException::class) fun cut()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExt): moq.MuxContainerFmp4ImportExt
	fun withSelect(select: moq.MuxSelectBroadcast): moq.MuxContainerFmp4ImportExt
	fun withCmaf(cmaf: kotlin.Boolean): moq.MuxContainerFmp4ImportExt
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerFmp4FinishedExt
	fun abort(err: moq.Error)
	@kotlin.jvm.Throws(MuxErrorException::class) fun rejoin()
	@kotlin.jvm.Throws(MuxErrorException::class) fun discontinuity()
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExt): moq.MuxContainerFmp4ImportExt
	}
}
class MuxContainerFmp4Finished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxContainerFmp4FinishedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxContainerFmp4FinishedExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxContainerFmp4Muxer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("timescale-kotlin") fun timescale(): moq.Timescale
	@kotlin.jvm.JvmName("withTimescale-kotlin") @kotlin.jvm.Throws(MuxErrorException::class) fun withTimescale(timescale: moq.Timescale): moq.MuxContainerFmp4Muxer
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun read(group: moq.GroupConsumer): kotlin.collections.List<moq.MuxContainerFrame>
	@kotlin.jvm.Throws(MuxErrorException::class) fun pictureSize(keyframe: moq.MuxContainerFrame): kotlin.Pair<kotlin.UInt, kotlin.UInt>?
	@kotlin.jvm.Throws(MuxErrorException::class) fun init(): rust2.std.Bytes?
	@kotlin.jvm.JvmName("fragment") @kotlin.jvm.Throws(MuxErrorException::class) fun fragment(sequence: kotlin.UInt, frames: kotlin.collections.List<moq.MuxContainerFrame>, end: moq.Timestamp?): rust2.std.Bytes
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun video(config: moq.HangCatalogVideoConfig): moq.MuxContainerFmp4Muxer
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MuxErrorException::class) fun audio(config: moq.HangCatalogAudioConfig): moq.MuxContainerFmp4Muxer
	}
}
class MuxContainerMkvImport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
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
class MuxContainerMkvImportExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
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
class MuxContainerMkvImportExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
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
class MuxContainerMkvFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxContainerMkvFinishedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxContainerMkvFinishedExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxContainerMp4Finish internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerMp4Finish
}
class MuxContainerTsExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsExt
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val mpegtsGet: moq.MuxContainerTsMpegts
	fun mpegtsSet(value: moq.MuxContainerTsMpegts)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsExt
	}
}
class MuxContainerTsMpegts internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsMpegts
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val tracksGet: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.MuxContainerTsTrack>>
	fun tracksSet(value: kotlin.collections.List<kotlin.Pair<rust2.std.Str, moq.MuxContainerTsTrack>>)
	val programDescriptorsGet: kotlin.collections.List<moq.MuxContainerTsDescriptor>
	fun programDescriptorsSet(value: kotlin.collections.List<moq.MuxContainerTsDescriptor>)
	val programGet: moq.MuxContainerTsProgram?
	fun programSet(value: moq.MuxContainerTsProgram?)
	val siGet: kotlin.collections.List<kotlin.Pair<kotlin.UShort, kotlin.collections.List<kotlin.Pair<kotlin.UByte, moq.MuxContainerTsSiEntry>>>>
	fun siSet(value: kotlin.collections.List<kotlin.Pair<kotlin.UShort, kotlin.collections.List<kotlin.Pair<kotlin.UByte, moq.MuxContainerTsSiEntry>>>>)
	@get:kotlin.jvm.JvmName("getMuxRateGet") val muxRateGet: kotlin.ULong?
	@kotlin.jvm.JvmName("muxRateSet") fun muxRateSet(value: kotlin.ULong?)
	val passthroughGet: moq.MuxContainerTsPassthroughTrack?
	fun passthroughSet(value: moq.MuxContainerTsPassthroughTrack?)
	fun isEmpty(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsMpegts
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(StringException::class) fun deserialize(deserializer: moq.Json): moq.MuxContainerTsMpegts
	}
}
class MuxContainerTsPassthroughTrack internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsPassthroughTrack
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val trackGet: rust2.std.Str
	fun trackSet(value: rust2.std.Str)
	@get:kotlin.jvm.JvmName("getPcrPidGet") val pcrPidGet: kotlin.UShort?
	@kotlin.jvm.JvmName("pcrPidSet") fun pcrPidSet(value: kotlin.UShort?)
	val randomAccessGet: kotlin.Boolean
	fun randomAccessSet(value: kotlin.Boolean)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(track: rust2.std.Str): moq.MuxContainerTsPassthroughTrack
	}
}
class MuxContainerTsPesPacket internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsPesPacket
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getStreamTypeGet") val streamTypeGet: kotlin.UByte
	@kotlin.jvm.JvmName("streamTypeSet") fun streamTypeSet(value: kotlin.UByte)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsPesPacket
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(streamType: kotlin.UByte): moq.MuxContainerTsPesPacket
	}
}
class MuxContainerTsProgram internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsProgram
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getTransportStreamIdGet") val transportStreamIdGet: kotlin.UShort
	@kotlin.jvm.JvmName("transportStreamIdSet") fun transportStreamIdSet(value: kotlin.UShort)
	@get:kotlin.jvm.JvmName("getProgramNumberGet") val programNumberGet: kotlin.UShort
	@kotlin.jvm.JvmName("programNumberSet") fun programNumberSet(value: kotlin.UShort)
	@get:kotlin.jvm.JvmName("getPmtPidGet") val pmtPidGet: kotlin.UShort
	@kotlin.jvm.JvmName("pmtPidSet") fun pmtPidSet(value: kotlin.UShort)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsProgram
	}
}
class MuxContainerTsSiEntry internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsSiEntry
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val trackGet: rust2.std.Str
	fun trackSet(value: rust2.std.Str)
	val intervalGet: rust2.std.Duration?
	fun intervalSet(value: rust2.std.Duration?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsSiEntry
	}
}
class MuxContainerTsTrack internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsTrack
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getPidGet") val pidGet: kotlin.UShort
	@kotlin.jvm.JvmName("pidSet") fun pidSet(value: kotlin.UShort)
	val descriptorsGet: kotlin.collections.List<moq.MuxContainerTsDescriptor>
	fun descriptorsSet(value: kotlin.collections.List<moq.MuxContainerTsDescriptor>)
	val verbatimGet: moq.MuxContainerTsVerbatim?
	fun verbatimSet(value: moq.MuxContainerTsVerbatim?)
	val pesPacketGet: moq.MuxContainerTsPesPacket?
	fun pesPacketSet(value: moq.MuxContainerTsPesPacket?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsTrack
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(pid: kotlin.UShort): moq.MuxContainerTsTrack
	}
}
class MuxContainerTsVerbatim internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsVerbatim
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getStreamTypeGet") val streamTypeGet: kotlin.UByte
	@kotlin.jvm.JvmName("streamTypeSet") fun streamTypeSet(value: kotlin.UByte)
	val framingGet: moq.MuxContainerTsFraming
	fun framingSet(value: moq.MuxContainerTsFraming)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsVerbatim
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(streamType: kotlin.UByte, framing: moq.MuxContainerTsFraming): moq.MuxContainerTsVerbatim
	}
}
class MuxContainerTsError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsError
}
class MuxContainerTsExportConsumer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("withMuxRate") fun withMuxRate(muxRate: kotlin.ULong): moq.MuxContainerTsExportConsumer
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MuxContainerFrame?
	fun stats(): moq.MuxContainerTsStatsExport
	@kotlin.jvm.JvmName("discontinuity") fun discontinuity(): kotlin.ULong
	@kotlin.jvm.Throws(MuxErrorException::class) fun follow(broadcast: moq.BroadcastConsumer, catalog: moq.MuxCatalogConsumer): moq.MuxContainerTsExportConsumer
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MuxContainerFrame>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(source: moq.MuxSource, catalog: moq.MuxCatalogConsumer, delay: rust2.std.Duration): moq.MuxContainerTsExportConsumer
	}
}
class MuxContainerTsFollower internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun withFollow(follow: rust2.std.Duration): moq.MuxContainerTsFollower
	fun withStitch(stitch: kotlin.Boolean): moq.MuxContainerTsFollower
	fun export(): moq.MuxContainerTsExportConsumer
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MuxContainerFrame?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MuxContainerFrame>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(export: moq.MuxContainerTsExportConsumer): moq.MuxContainerTsFollower
	}
}
class MuxContainerTsFollowerRelease internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun withFollow(follow: rust2.std.Duration): moq.MuxContainerTsFollowerRelease
	fun withStitch(stitch: kotlin.Boolean): moq.MuxContainerTsFollowerRelease
	fun export(): moq.MuxContainerTsRelease
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MuxContainerFrame?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MuxContainerFrame>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(export: moq.MuxContainerTsRelease): moq.MuxContainerTsFollowerRelease
	}
}
class MuxContainerTsPassthrough internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExt): moq.MuxContainerTsPassthrough
	@kotlin.jvm.JvmName("withPcrPid") fun withPcrPid(pid: kotlin.UShort): moq.MuxContainerTsPassthrough
	fun track(): rust2.std.Str
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerTsPassthroughFinished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExt): moq.MuxContainerTsPassthrough
	}
}
class MuxContainerTsPassthroughUnit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebase): moq.MuxContainerTsPassthroughUnit
	@kotlin.jvm.JvmName("withPcrPid") fun withPcrPid(pid: kotlin.UShort): moq.MuxContainerTsPassthroughUnit
	fun track(): rust2.std.Str
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerTsPassthroughFinishedUnit
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReserved): moq.MuxContainerTsPassthroughUnit
	}
}
class MuxContainerTsPassthroughExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExtra): moq.MuxContainerTsPassthroughExtra
	@kotlin.jvm.JvmName("withPcrPid") fun withPcrPid(pid: kotlin.UShort): moq.MuxContainerTsPassthroughExtra
	fun track(): rust2.std.Str
	@kotlin.jvm.Throws(MuxErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxErrorException::class) fun finish(): moq.MuxContainerTsPassthroughFinishedExtra
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExtra): moq.MuxContainerTsPassthroughExtra
	}
}
class MuxContainerTsPrograms internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun decode(data: rust2.std.Bytes)
	fun stats(): moq.MuxContainerTsStatsSnapshot
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun finish(): moq.MuxContainerTsProgramsFinished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(origin: moq.OriginProducer, name: moq.Path, config: moq.MuxCatalogConfig): moq.MuxContainerTsPrograms
	}
}
class MuxContainerTsRelease internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("dropped") fun dropped(): kotlin.ULong
	fun drift(): kotlin.Double?
	@kotlin.jvm.JvmName("outOfTolerance") fun outOfTolerance(): kotlin.ULong
	fun stats(): moq.MuxContainerTsStatsRelease
	@kotlin.jvm.Throws(MuxErrorException::class) suspend fun next(): moq.MuxContainerFrame?
	fun asFlow(): kotlinx.coroutines.flow.Flow<moq.MuxContainerFrame>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxErrorException::class) suspend fun new(source: moq.MuxSource, catalogFormat: moq.MuxCatalogCatalogFormat, delay: rust2.std.Duration): moq.MuxContainerTsRelease
	}
}
class MuxContainerTsRepublish internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.JvmName("withProgram") fun withProgram(program: kotlin.UShort): moq.MuxContainerTsRepublish
	fun broadcast(): moq.BroadcastProducer
	fun catalog(): moq.MuxCatalogProducerExt
	fun identity(): moq.Identity
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun decode(data: rust2.std.Bytes): moq.MuxContainerTsRepublished?
	fun stats(): moq.MuxContainerTsStatsSnapshot
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun finish(): moq.MuxContainerTsRepublishFinished
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") @kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun new(origin: moq.OriginProducer, name: moq.Path, identity: moq.Identity, config: moq.MuxCatalogConfig): moq.MuxContainerTsRepublish
	}
}
class MuxContainerTsRepublished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsRepublished
	val stepGet: moq.MuxContainerTsStep
	fun stepSet(value: moq.MuxContainerTsStep)
	val statsGet: moq.MuxContainerTsStatsSnapshot
	fun statsSet(value: moq.MuxContainerTsStatsSnapshot)
}
class MuxContainerTsImport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebase): moq.MuxContainerTsImport
	@kotlin.jvm.JvmName("withProgram") fun withProgram(program: kotlin.UShort): moq.MuxContainerTsImport
	fun withContainer(container: moq.HangCatalogContainer): moq.MuxContainerTsImport
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun finish(): moq.MuxContainerTsFinished
	fun stats(): moq.MuxContainerTsStatsSnapshot
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReserved): moq.MuxContainerTsImport
	}
}
class MuxContainerTsImportExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExtra): moq.MuxContainerTsImportExtra
	@kotlin.jvm.JvmName("withProgram") fun withProgram(program: kotlin.UShort): moq.MuxContainerTsImportExtra
	fun withContainer(container: moq.HangCatalogContainer): moq.MuxContainerTsImportExtra
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun finish(): moq.MuxContainerTsFinishedExtra
	fun stats(): moq.MuxContainerTsStatsSnapshot
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExtra): moq.MuxContainerTsImportExtra
	}
}
class MuxContainerTsImportExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun withTimebase(timebase: moq.MuxCatalogTimebaseExt): moq.MuxContainerTsImportExt
	@kotlin.jvm.JvmName("withProgram") fun withProgram(program: kotlin.UShort): moq.MuxContainerTsImportExt
	fun withContainer(container: moq.HangCatalogContainer): moq.MuxContainerTsImportExt
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun decode(data: rust2.std.Bytes)
	@kotlin.jvm.Throws(MuxContainerTsErrorException::class) fun finish(): moq.MuxContainerTsFinishedExt
	fun stats(): moq.MuxContainerTsStatsSnapshot
	fun abort(err: moq.Error)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(broadcast: moq.BroadcastProducer, reserved: moq.MuxCatalogReservedExt): moq.MuxContainerTsImportExt
	}
}
class MuxContainerTsFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun stats(): moq.MuxContainerTsStatsSnapshot
	fun abort(err: moq.Error)
}
class MuxContainerTsFinishedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun stats(): moq.MuxContainerTsStatsSnapshot
	fun abort(err: moq.Error)
}
class MuxContainerTsFinishedExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun stats(): moq.MuxContainerTsStatsSnapshot
	fun abort(err: moq.Error)
}
class MuxImportContainerFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxImportContainerFinishedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxImportContainerFinishedExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun abort(err: moq.Error)
}
class MuxImportTrackFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun name(): rust2.std.Str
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
class MuxContainerTsPassthroughFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun track(): rust2.std.Str
	fun abort(err: moq.Error)
}
class MuxContainerTsPassthroughFinishedUnit internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun track(): rust2.std.Str
	fun abort(err: moq.Error)
}
class MuxContainerTsPassthroughFinishedExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun track(): rust2.std.Str
	fun abort(err: moq.Error)
}
class MuxContainerTsProgramsFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun broadcasts(): kotlin.collections.List<moq.BroadcastProducer>
	fun stats(): moq.MuxContainerTsStatsSnapshot
	fun abort(err: moq.Error)
}
class MuxContainerTsRepublishFinished internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun broadcast(): moq.BroadcastProducer
	fun stats(): moq.MuxContainerTsStatsSnapshot
	fun abort(err: moq.Error)
}
class MuxContainerTsStatsReport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsStatsReport
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val mpegtsGet: moq.MuxContainerTsStatsSnapshot?
	fun mpegtsSet(value: moq.MuxContainerTsStatsSnapshot?)
	val releaseGet: moq.MuxContainerTsStatsRelease?
	fun releaseSet(value: moq.MuxContainerTsStatsRelease?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsReport
	}
}
class MuxContainerTsStatsSnapshot internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsStatsSnapshot
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val streamsGet: kotlin.collections.List<kotlin.Pair<kotlin.UShort, moq.MuxContainerTsStatsStream>>
	fun streamsSet(value: kotlin.collections.List<kotlin.Pair<kotlin.UShort, moq.MuxContainerTsStatsStream>>)
	@get:kotlin.jvm.JvmName("getCrcErrorGet") val crcErrorGet: kotlin.ULong
	@kotlin.jvm.JvmName("crcErrorSet") fun crcErrorSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getTsSyncLossGet") val tsSyncLossGet: kotlin.ULong
	@kotlin.jvm.JvmName("tsSyncLossSet") fun tsSyncLossSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getSyncByteErrorGet") val syncByteErrorGet: kotlin.ULong
	@kotlin.jvm.JvmName("syncByteErrorSet") fun syncByteErrorSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getPatErrorGet") val patErrorGet: kotlin.ULong
	@kotlin.jvm.JvmName("patErrorSet") fun patErrorSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getContinuityCountErrorGet") val continuityCountErrorGet: kotlin.ULong
	@kotlin.jvm.JvmName("continuityCountErrorSet") fun continuityCountErrorSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getPmtErrorGet") val pmtErrorGet: kotlin.ULong
	@kotlin.jvm.JvmName("pmtErrorSet") fun pmtErrorSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getTransportErrorGet") val transportErrorGet: kotlin.ULong
	@kotlin.jvm.JvmName("transportErrorSet") fun transportErrorSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getPcrRepetitionErrorGet") val pcrRepetitionErrorGet: kotlin.ULong
	@kotlin.jvm.JvmName("pcrRepetitionErrorSet") fun pcrRepetitionErrorSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getPcrDiscontinuityIndicatorErrorGet") val pcrDiscontinuityIndicatorErrorGet: kotlin.ULong
	@kotlin.jvm.JvmName("pcrDiscontinuityIndicatorErrorSet") fun pcrDiscontinuityIndicatorErrorSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getPtsErrorGet") val ptsErrorGet: kotlin.ULong
	@kotlin.jvm.JvmName("ptsErrorSet") fun ptsErrorSet(value: kotlin.ULong)
	fun isEmpty(): kotlin.Boolean
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsSnapshot
	}
}
class MuxContainerTsStatsStream internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsStatsStream
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val trackGet: rust2.std.Str
	fun trackSet(value: rust2.std.Str)
	val classGet: moq.MuxContainerTsStatsClass
	fun classSet(value: moq.MuxContainerTsStatsClass)
	@get:kotlin.jvm.JvmName("getUnitsGet") val unitsGet: kotlin.ULong
	@kotlin.jvm.JvmName("unitsSet") fun unitsSet(value: kotlin.ULong)
	val quietGet: rust2.std.Duration?
	fun quietSet(value: rust2.std.Duration?)
	@get:kotlin.jvm.JvmName("getResyncsGet") val resyncsGet: kotlin.ULong
	@kotlin.jvm.JvmName("resyncsSet") fun resyncsSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getDiscardedGet") val discardedGet: kotlin.ULong
	@kotlin.jvm.JvmName("discardedSet") fun discardedSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getUnconfirmedGet") val unconfirmedGet: kotlin.ULong
	@kotlin.jvm.JvmName("unconfirmedSet") fun unconfirmedSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getDamagedGet") val damagedGet: kotlin.ULong
	@kotlin.jvm.JvmName("damagedSet") fun damagedSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getUnplacedGet") val unplacedGet: kotlin.ULong
	@kotlin.jvm.JvmName("unplacedSet") fun unplacedSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getRefusedGet") val refusedGet: kotlin.ULong
	@kotlin.jvm.JvmName("refusedSet") fun refusedSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getContinuityCountErrorGet") val continuityCountErrorGet: kotlin.ULong
	@kotlin.jvm.JvmName("continuityCountErrorSet") fun continuityCountErrorSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getTransportErrorGet") val transportErrorGet: kotlin.ULong
	@kotlin.jvm.JvmName("transportErrorSet") fun transportErrorSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getPtsErrorGet") val ptsErrorGet: kotlin.ULong
	@kotlin.jvm.JvmName("ptsErrorSet") fun ptsErrorSet(value: kotlin.ULong)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsStream
	}
}
class MuxContainerTsStatsExport internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsStatsExport
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val streamsGet: kotlin.collections.List<kotlin.Pair<kotlin.UShort, moq.MuxContainerTsStatsStream>>
	fun streamsSet(value: kotlin.collections.List<kotlin.Pair<kotlin.UShort, moq.MuxContainerTsStatsStream>>)
	val releaseGet: moq.MuxContainerTsStatsRelease
	fun releaseSet(value: moq.MuxContainerTsStatsRelease)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsExport
	}
}
class MuxContainerTsStatsRelease internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MuxContainerTsStatsRelease
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	@get:kotlin.jvm.JvmName("getDroppedGet") val droppedGet: kotlin.ULong
	@kotlin.jvm.JvmName("droppedSet") fun droppedSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getTrimmedGet") val trimmedGet: kotlin.ULong
	@kotlin.jvm.JvmName("trimmedSet") fun trimmedSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getGapsGet") val gapsGet: kotlin.ULong
	@kotlin.jvm.JvmName("gapsSet") fun gapsSet(value: kotlin.ULong)
	val marginGet: kotlin.Long?
	fun marginSet(value: kotlin.Long?)
	val offsetGet: kotlin.Long?
	fun offsetSet(value: kotlin.Long?)
	val driftGet: kotlin.Double?
	fun driftSet(value: kotlin.Double?)
	@get:kotlin.jvm.JvmName("getOutOfToleranceGet") val outOfToleranceGet: kotlin.ULong
	@kotlin.jvm.JvmName("outOfToleranceSet") fun outOfToleranceSet(value: kotlin.ULong)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsRelease
	}
}
class MuxContainerTsStatsLog internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun sample(latest: moq.MuxContainerTsStatsSnapshot)
	fun finish(latest: moq.MuxContainerTsStatsSnapshot)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MuxContainerTsStatsLog
		@kotlin.jvm.JvmStatic val INTERVAL: rust2.std.Duration
	}
}
class MoqTokioAddrs internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioAddrs
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun or(addr: moq.MoqTokioConnectAddr): moq.MoqTokioAddrs
	fun asSlice(): kotlin.collections.List<moq.MoqTokioConnectAddr>
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(addr: moq.MoqTokioConnectAddr): moq.MoqTokioAddrs
		@kotlin.jvm.JvmStatic fun collect(urls: kotlin.collections.List<moq.MoqTokioConnectAddr>): moq.MoqTokioAddrs?
	}
}
class MoqTokioCliDeprecated internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioCliDeprecated
	fun isEmpty(): kotlin.Boolean
	fun extend(other: moq.MoqTokioCliDeprecated)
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
class MoqTokioHold internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
}
class MoqTokioTcpTlsAcceptor internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun clone(): moq.MoqTokioTcpTlsAcceptor
	fun config(): moq.RustlsServerConfig
	fun offered(alpns: kotlin.collections.List<rust2.std.Bytes>): kotlin.Boolean
}
class MoqTokioAcceptHealth internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioAcceptHealth
	fun listener(): rust2.std.Str
	fun accepted()
	fun failed(err: moq.IoError): rust2.std.Duration?
	@kotlin.jvm.JvmName("failures") fun failures(failure: moq.MoqTokioAcceptFailure): kotlin.ULong
	fun stalled(): rust2.std.Duration?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(listener: rust2.std.StaticStr): moq.MoqTokioAcceptHealth
	}
}
class MoqJsonTimedCatalogExtra internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqJsonTimedCatalogExtra
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val valueGet: moq.HangCatalog_Extra
	fun valueSet(value: moq.HangCatalog_Extra)
	val atGet: moq.Timestamp
	fun atSet(value: moq.Timestamp)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: moq.HangCatalog_Extra, at: moq.Timestamp): moq.MoqJsonTimedCatalogExtra
	}
}
class MoqJsonTimedCatalogExt internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqJsonTimedCatalogExt
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val valueGet: moq.HangCatalogExt
	fun valueSet(value: moq.HangCatalogExt)
	val atGet: moq.Timestamp
	fun atSet(value: moq.Timestamp)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: moq.HangCatalogExt, at: moq.Timestamp): moq.MoqJsonTimedCatalogExt
	}
}
class MoqJsonTimedCatalog internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqJsonTimedCatalog
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val valueGet: moq.HangCatalog
	fun valueSet(value: moq.HangCatalog)
	val atGet: moq.Timestamp
	fun atSet(value: moq.Timestamp)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: moq.HangCatalog, at: moq.Timestamp): moq.MoqJsonTimedCatalog
	}
}
class MoqJsonTimedJson internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqJsonTimedJson
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val valueGet: moq.Json
	fun valueSet(value: moq.Json)
	val atGet: moq.Timestamp
	fun atSet(value: moq.Timestamp)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(value: moq.Json, at: moq.Timestamp): moq.MoqJsonTimedJson
	}
}
class RustlsClientConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.RustlsClientConfig
	val alpnProtocolsGet: kotlin.collections.List<rust2.std.Bytes>
	fun alpnProtocolsSet(value: kotlin.collections.List<rust2.std.Bytes>)
	val checkSelectedAlpnGet: kotlin.Boolean
	fun checkSelectedAlpnSet(value: kotlin.Boolean)
	val resumptionGet: moq.RustlsClientResumption
	fun resumptionSet(value: moq.RustlsClientResumption)
	@get:kotlin.jvm.JvmName("getMaxFragmentSizeGet") val maxFragmentSizeGet: rust2.std.USize?
	@kotlin.jvm.JvmName("maxFragmentSizeSet") fun maxFragmentSizeSet(value: rust2.std.USize?)
	val clientAuthCertResolverGet: moq.RustlsResolvesClientCert
	fun clientAuthCertResolverSet(value: moq.RustlsResolvesClientCert)
	val enableSniGet: kotlin.Boolean
	fun enableSniSet(value: kotlin.Boolean)
	val keyLogGet: moq.RustlsKeyLog
	fun keyLogSet(value: moq.RustlsKeyLog)
	val enableSecretExtractionGet: kotlin.Boolean
	fun enableSecretExtractionSet(value: kotlin.Boolean)
	val enableEarlyDataGet: kotlin.Boolean
	fun enableEarlyDataSet(value: kotlin.Boolean)
	val requireEmsGet: kotlin.Boolean
	fun requireEmsSet(value: kotlin.Boolean)
	val timeProviderGet: moq.RustlsTimeProvider
	fun timeProviderSet(value: moq.RustlsTimeProvider)
	val certDecompressorsGet: kotlin.collections.List<moq.RustlsCertDecompressor>
	fun certDecompressorsSet(value: kotlin.collections.List<moq.RustlsCertDecompressor>)
	val certCompressorsGet: kotlin.collections.List<moq.RustlsCertCompressor>
	fun certCompressorsSet(value: kotlin.collections.List<moq.RustlsCertCompressor>)
	val certCompressionCacheGet: moq.RustlsCompressionCache
	fun certCompressionCacheSet(value: moq.RustlsCompressionCache)
	val sendTicketRequestGet: moq.RustlsClientTicketRequest?
	fun sendTicketRequestSet(value: moq.RustlsClientTicketRequest?)
	fun fips(): kotlin.Boolean
	fun cryptoProvider(): moq.RustlsCryptoProvider
	fun dangerous(): moq.RustlsClientDangerDangerousClientConfig
}
class RustlsRootCertStore internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.RustlsRootCertStore
	val rootsGet: kotlin.collections.List<moq.RustlsPkiTypesTrustAnchor>
	fun rootsSet(value: kotlin.collections.List<moq.RustlsPkiTypesTrustAnchor>)
	fun addParsableCertificates(derCerts: kotlin.collections.List<moq.RustlsPkiTypesCertificateDer>): kotlin.Pair<rust2.std.USize, rust2.std.USize>
	@kotlin.jvm.Throws(StringException::class) fun add(der: moq.RustlsPkiTypesCertificateDer)
	fun subjects(): kotlin.collections.List<moq.RustlsDistinguishedName>
	fun isEmpty(): kotlin.Boolean
	@kotlin.jvm.JvmName("len-kotlin") fun len(): rust2.std.USize
	companion object {
		@kotlin.jvm.JvmStatic fun empty(): moq.RustlsRootCertStore
	}
}
class RustlsPkiTypesCertificateDer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.RustlsPkiTypesCertificateDer
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun intoOwned(): moq.RustlsPkiTypesCertificateDer
	companion object {
		@kotlin.jvm.JvmStatic fun fromSlice(bytes: rust2.std.StaticBytes): moq.RustlsPkiTypesCertificateDer
	}
}
class MoqTokioConnectResolved internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioConnectResolved
	val bindGet: rust2.std.SocketAddr
	fun bindSet(value: rust2.std.SocketAddr)
	val raceGet: rust2.std.Duration
	fun raceSet(value: rust2.std.Duration)
	val resolutionDelayGet: rust2.std.Duration
	fun resolutionDelaySet(value: rust2.std.Duration)
	val timeoutGet: rust2.std.Duration?
	fun timeoutSet(value: rust2.std.Duration?)
}
class MoqTokioConnectionHandover internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioConnectionHandover
	val redirectGet: moq.MoqTokioRedirect
	fun redirectSet(value: moq.MoqTokioRedirect)
	val handoverGet: moq.TokioDuration?
	fun handoverSet(value: moq.TokioDuration?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioConnectionHandover
	}
}
class MoqTokioWebsocketConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioWebsocketConfig
	val enabledGet: kotlin.Boolean?
	fun enabledSet(value: kotlin.Boolean?)
	val delayGet: moq.TokioDuration?
	fun delaySet(value: moq.TokioDuration?)
	fun resolve(): moq.MoqTokioWebsocketResolved
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioWebsocketConfig
	}
}
class MoqTokioConnectionObservation internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioConnectionObservation
	@get:kotlin.jvm.JvmName("getRevisionGet") val revisionGet: kotlin.ULong
	@kotlin.jvm.JvmName("revisionSet") fun revisionSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getConnectsGet") val connectsGet: kotlin.ULong
	@kotlin.jvm.JvmName("connectsSet") fun connectsSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getLastConnectedGet") val lastConnectedGet: moq.ClockInstant?
	@kotlin.jvm.JvmName("lastConnectedSet") fun lastConnectedSet(value: moq.ClockInstant?)
	val phaseGet: moq.MoqTokioConnectionPhase
	fun phaseSet(value: moq.MoqTokioConnectionPhase)
}
class MoqTokioConnectionSnapshot internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	val statsGet: moq.SessionStats
	fun statsSet(value: moq.SessionStats)
	val versionGet: moq.Version
	fun versionSet(value: moq.Version)
}
class MoqTokioListenResolved internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioListenResolved
	val bindGet: moq.TokioListenBind?
	fun bindSet(value: moq.TokioListenBind?)
	val versionsGet: moq.Versions
	fun versionsSet(value: moq.Versions)
	val implementationGet: rust2.std.Str?
	fun implementationSet(value: rust2.std.Str?)
	val timeoutGet: rust2.std.Duration?
	fun timeoutSet(value: rust2.std.Duration?)
	val tlsGet: moq.TokioTlsListen
	fun tlsSet(value: moq.TokioTlsListen)
	@get:kotlin.jvm.JvmName("getPreferredV4Get") val preferredV4Get: rust2.std.SocketAddrV4?
	@kotlin.jvm.JvmName("preferredV4Set") fun preferredV4Set(value: rust2.std.SocketAddrV4?)
	val preferredV6Get: rust2.std.SocketAddrV6?
	fun preferredV6Set(value: rust2.std.SocketAddrV6?)
	val lbGet: moq.MoqTokioListenLoadBalancer
	fun lbSet(value: moq.MoqTokioListenLoadBalancer)
	val resetSecretGet: rust2.std.PathBuf?
	fun resetSecretSet(value: rust2.std.PathBuf?)
}
class MoqTokioTcpConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioTcpConfig
	val bindGet: rust2.std.SocketAddr?
	fun bindSet(value: rust2.std.SocketAddr?)
	val tlsGet: kotlin.Boolean?
	fun tlsSet(value: kotlin.Boolean?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioTcpConfig
	}
}
class MoqTokioUnixConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioUnixConfig
	val bindGet: rust2.std.PathBuf?
	fun bindSet(value: rust2.std.PathBuf?)
	val allowGet: moq.MoqTokioUnixAllow
	fun allowSet(value: moq.MoqTokioUnixAllow)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioUnixConfig
	}
}
class MoqTokioListenLoadBalancer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioListenLoadBalancer
	val idGet: moq.MoqTokioQuicServerId?
	fun idSet(value: moq.MoqTokioQuicServerId?)
	@get:kotlin.jvm.JvmName("getNonceGet") val nonceGet: rust2.std.USize?
	@kotlin.jvm.JvmName("nonceSet") fun nonceSet(value: rust2.std.USize?)
	val forwardGet: moq.MoqTokioListenForward
	fun forwardSet(value: moq.MoqTokioListenForward)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioListenLoadBalancer
	}
}
class MoqTokioListenReset internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioListenReset
	val secretGet: rust2.std.PathBuf?
	fun secretSet(value: rust2.std.PathBuf?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioListenReset
	}
}
class MoqTokioQuicResolved internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioQuicResolved
	@get:kotlin.jvm.JvmName("getMaxStreamsGet") val maxStreamsGet: kotlin.ULong
	@kotlin.jvm.JvmName("maxStreamsSet") fun maxStreamsSet(value: kotlin.ULong)
	val gsoGet: kotlin.Boolean?
	fun gsoSet(value: kotlin.Boolean?)
	val idleTimeoutGet: rust2.std.Duration?
	fun idleTimeoutSet(value: rust2.std.Duration?)
	val pingIntervalGet: rust2.std.Duration?
	fun pingIntervalSet(value: rust2.std.Duration?)
	val mtuDiscoveryGet: kotlin.Boolean
	fun mtuDiscoverySet(value: kotlin.Boolean)
	val congestionControlGet: moq.MoqTokioQuicCongestionControl
	fun congestionControlSet(value: moq.MoqTokioQuicCongestionControl)
	@get:kotlin.jvm.JvmName("getReceiveWindowGet") val receiveWindowGet: kotlin.ULong
	@kotlin.jvm.JvmName("receiveWindowSet") fun receiveWindowSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getStreamReceiveWindowGet") val streamReceiveWindowGet: kotlin.ULong
	@kotlin.jvm.JvmName("streamReceiveWindowSet") fun streamReceiveWindowSet(value: kotlin.ULong)
	@get:kotlin.jvm.JvmName("getSendWindowGet") val sendWindowGet: kotlin.ULong
	@kotlin.jvm.JvmName("sendWindowSet") fun sendWindowSet(value: kotlin.ULong)
	val qlogGet: rust2.std.PathBuf?
	fun qlogSet(value: rust2.std.PathBuf?)
	val keylogGet: rust2.std.PathBuf?
	fun keylogSet(value: rust2.std.PathBuf?)
	fun limits(): moq.KuicLimits
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioQuicResolved
	}
}
class KuicSockAdmissionAdmission internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.KuicSockAdmissionAdmission
	fun enter(): moq.KuicSockAdmissionAdmitted?
	fun drain()
	@kotlin.jvm.JvmName("close_-kotlin") suspend fun close_(): moq.ClockInstant
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.KuicSockAdmissionAdmission
	}
}
class MoqTokioWebsocketListener internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	@kotlin.jvm.Throws(MoqTokioWebsocketErrorException::class) fun withProtocols(protocols: kotlin.collections.List<rust2.std.Str>): moq.MoqTokioWebsocketListener
	fun withQuic(quic: moq.MoqTokioQuicResolved): moq.MoqTokioWebsocketListener
	@kotlin.jvm.Throws(MoqTokioWebsocketErrorException::class) fun localAddr(): rust2.std.SocketAddr
	fun acceptHealth(): moq.MoqTokioAcceptHealth
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MoqTokioWebsocketErrorException::class) suspend fun bind(addr: rust2.std.SocketAddr): moq.MoqTokioWebsocketListener
	}
}
class MoqTokioQuicDemuxDemux internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioQuicDemuxDemux
	fun counters(): moq.KuicSockDemuxCounters
	fun webrtc(): moq.MoqTokioQuicDemuxWebRtc
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioQuicDemuxDemux
	}
}
class MoqTokioServerStreams internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioServerStreams
	}
}
class MoqTokioServerQuicLimits internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioServerQuicLimits
	@kotlin.jvm.Throws(StringException::class) fun set(limits: moq.KuicLimits)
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
class MoqTokioConnectAddr internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioConnectAddr
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun url(): moq.Url
	fun addresses(): kotlin.collections.List<rust2.std.SocketAddr>?
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("new_") fun new(url: moq.Url): moq.MoqTokioConnectAddr
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(MoqTokioConnectErrorException::class) fun pinned(url: moq.Url, addrs: kotlin.collections.List<rust2.std.SocketAddr>): moq.MoqTokioConnectAddr
	}
}
class RustlsPkiTypesTrustAnchor internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.RustlsPkiTypesTrustAnchor
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	val subjectGet: moq.RustlsPkiTypesDer
	fun subjectSet(value: moq.RustlsPkiTypesDer)
	val subjectPublicKeyInfoGet: moq.RustlsPkiTypesDer
	fun subjectPublicKeyInfoSet(value: moq.RustlsPkiTypesDer)
	val nameConstraintsGet: moq.RustlsPkiTypesDer?
	fun nameConstraintsSet(value: moq.RustlsPkiTypesDer?)
	fun toOwned(): moq.RustlsPkiTypesTrustAnchor
}
class MoqTokioConnectionPhase internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioConnectionPhase
}
class MoqTokioQuicServerId internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioQuicServerId
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
}
class MoqTokioListenForward internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioListenForward
	val bindGet: rust2.std.SocketAddr?
	fun bindSet(value: rust2.std.SocketAddr?)
	val keyGet: rust2.std.PathBuf?
	fun keySet(value: rust2.std.PathBuf?)
	val peersGet: rust2.std.PathBuf?
	fun peersSet(value: rust2.std.PathBuf?)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioListenForward
	}
}
class RustlsClientDangerDangerousClientConfig internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	val cfgGet: moq.RustlsClientConfig
}
class RustlsClientResumption internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.RustlsClientResumption
	fun tls12Resumption(tls12: moq.RustlsClientTls12Resumption): moq.RustlsClientResumption
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.RustlsClientResumption
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("inMemorySessions-kotlin") fun inMemorySessions(num: rust2.std.USize): moq.RustlsClientResumption
		@kotlin.jvm.JvmStatic fun disabled(): moq.RustlsClientResumption
	}
}
class RustlsDistinguishedName internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.RustlsDistinguishedName
	companion object {
		@kotlin.jvm.JvmStatic fun inSequence(bytes: rust2.std.Bytes): moq.RustlsDistinguishedName
	}
}
class MoqTokioWebsocketResolved internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioWebsocketResolved
	val enabledGet: kotlin.Boolean
	fun enabledSet(value: kotlin.Boolean)
	val delayGet: rust2.std.Duration
	fun delaySet(value: rust2.std.Duration)
}
class MoqTokioUnixAllow internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioUnixAllow
	@get:kotlin.jvm.JvmName("getUidGet") val uidGet: kotlin.UIntArray
	@kotlin.jvm.JvmName("uidSet") fun uidSet(value: kotlin.UIntArray)
	@get:kotlin.jvm.JvmName("getGidGet") val gidGet: kotlin.UIntArray
	@kotlin.jvm.JvmName("gidSet") fun gidSet(value: kotlin.UIntArray)
	val pidGet: kotlin.IntArray
	fun pidSet(value: kotlin.IntArray)
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.MoqTokioUnixAllow
	}
}
class KuicSockAdmissionAdmitted internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
}
class MoqTokioWebsocketError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
}
class KuicSockDemuxCounters internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.KuicSockDemuxCounters
	fun discard(reason: moq.KuicSockDemuxDiscard)
	@kotlin.jvm.JvmName("get") fun get(reason: moq.KuicSockDemuxDiscard): kotlin.ULong
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.JvmName("default_") fun default(): moq.KuicSockDemuxCounters
	}
}
class MoqTokioQuicDemuxWebRtc internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	suspend fun recv(): moq.MoqTokioQuicDemuxDatagram?
	fun pin(remote: rust2.std.SocketAddr): moq.KuicSockDemuxPin
}
class RustlsPkiTypesDer internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.RustlsPkiTypesDer
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic fun fromSlice(der: rust2.std.StaticBytes): moq.RustlsPkiTypesDer
	}
}
class MoqTokioQuicDemuxDatagram internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
	fun clone(): moq.MoqTokioQuicDemuxDatagram
	val remoteGet: rust2.std.SocketAddr
	fun remoteSet(value: rust2.std.SocketAddr)
	val localGet: rust2.std.IpAddr?
	fun localSet(value: rust2.std.IpAddr?)
	val dataGet: rust2.std.Bytes
	fun dataSet(value: rust2.std.Bytes)
}
class KuicSockDemuxPin internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun debug(): kotlin.String
}
class Url internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing, kotlin.Comparable<Url> {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun clone(): moq.Url
	override fun equals(other: kotlin.Any?): kotlin.Boolean
	override fun hashCode(): kotlin.Int
	fun partialCompareTo(other: moq.Url): kotlin.Int?
	override fun compareTo(other: moq.Url): kotlin.Int
	companion object {
		@kotlin.jvm.JvmStatic @kotlin.jvm.Throws(StringException::class) fun parse(input: rust2.std.Str): moq.Url
	}
}
class Json internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	fun toText(): rust2.std.Str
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
class IoError internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, rust2.std.HandleBearing {
	override fun close()
	final override fun toString(): kotlin.String
	fun debug(): kotlin.String
	fun kind(): moq.IoErrorKind
	fun rawOsError(): kotlin.Int?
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
fun hangEchoIsEcho(path: moq.Path): kotlin.Boolean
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
