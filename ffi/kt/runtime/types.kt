// rust2-std's Kotlin types, beside std.kt in its package: Rust's std values no Kotlin or Java
// type holds exactly, each exact by construction, with checked conversions to and from the
// idiomatic type that throw `IllegalArgumentException` for a value the other cannot hold.
//
// Plain Java reaches each as Kotlin does: a getter Kotlin would mangle for an unsigned
// integer is pinned to its own name, and the internal statics named `*-java`, public on the
// JVM, stand in for what Java cannot call, a constructor taking an unsigned integer or a
// value class's member. Java holds a value class as its class.

@file:kotlin.jvm.JvmName("Types")
@file:kotlin.OptIn(RuntimeApi::class, kotlin.ExperimentalUnsignedTypes::class)

package rust2.std

import kotlin.time.Duration.Companion.nanoseconds
import kotlin.time.Duration.Companion.seconds

/**
 * Plain Java's conversions between each unsigned integer, boxed, as a nullable or generic
 * one crosses the JVM, and the signed primitive of its bits, which Java has no other way to
 * make or read.
 */
object Unsigned {
	/** The `UByte` of [bits]. */
	@kotlin.jvm.JvmStatic
	@kotlin.jvm.JvmName("box")
	fun box(bits: Byte): UByte? = bits.toUByte()

	/** The `UShort` of [bits]. */
	@kotlin.jvm.JvmStatic
	@kotlin.jvm.JvmName("box")
	fun box(bits: Short): UShort? = bits.toUShort()

	/** The `UInt` of [bits]. */
	@kotlin.jvm.JvmStatic
	@kotlin.jvm.JvmName("box")
	fun box(bits: Int): UInt? = bits.toUInt()

	/** The `ULong` of [bits]. */
	@kotlin.jvm.JvmStatic
	@kotlin.jvm.JvmName("box")
	fun box(bits: Long): ULong? = bits.toULong()

	/** [value]'s bits, throwing `NullPointerException` for null. */
	@kotlin.jvm.JvmStatic
	@kotlin.jvm.JvmName("bits")
	fun bits(value: UByte?): Byte = value!!.toByte()

	/** [value]'s bits, throwing `NullPointerException` for null. */
	@kotlin.jvm.JvmStatic
	@kotlin.jvm.JvmName("bits")
	fun bits(value: UShort?): Short = value!!.toShort()

	/** [value]'s bits, throwing `NullPointerException` for null. */
	@kotlin.jvm.JvmStatic
	@kotlin.jvm.JvmName("bits")
	fun bits(value: UInt?): Int = value!!.toInt()

	/** [value]'s bits, throwing `NullPointerException` for null. */
	@kotlin.jvm.JvmStatic
	@kotlin.jvm.JvmName("bits")
	fun bits(value: ULong?): Long = value!!.toLong()
}

/**
 * A Rust `Duration`: whole seconds, any `u64`, and nanoseconds below one second, so it holds
 * every Rust duration exactly, where a `kotlin.time.Duration` past about 146 years drops
 * what is below a millisecond and one past `Long.MAX_VALUE` seconds is infinite.
 */
class Duration(@get:kotlin.jvm.JvmName("getSecs") val secs: ULong, @get:kotlin.jvm.JvmName("getNanos") val nanos: UInt = 0u) : kotlin.Comparable<Duration> {
	init {
		kotlin.require(nanos < NANOS) { "$nanos nanoseconds is not below a second" }
	}

	/** [duration] exactly, throwing `IllegalArgumentException` for a negative or infinite one, which Rust's has no form of. */
	constructor(duration: kotlin.time.Duration) : this(seconds(duration), duration.toComponents { _, nanos -> nanos.toUInt() })

	/** This as a `kotlin.time.Duration`, throwing `IllegalArgumentException` where one cannot hold it exactly. */
	fun toKotlinDuration(): kotlin.time.Duration {
		val d = when {
			secs > Long.MAX_VALUE.toULong() -> kotlin.time.Duration.INFINITE
			else -> secs.toLong().seconds + nanos.toInt().nanoseconds
		}
		val exact = d.isFinite() && d.toComponents { s, n -> s.toULong() == secs && n.toUInt() == nanos }
		kotlin.require(exact) { "$this has no exact kotlin.time.Duration" }
		return d
	}

	override fun compareTo(other: Duration): Int = when (val c = secs.compareTo(other.secs)) {
		0 -> nanos.compareTo(other.nanos)
		else -> c
	}

	override fun equals(other: Any?): Boolean = other is Duration && secs == other.secs && nanos == other.nanos

	override fun hashCode(): Int = 31 * secs.hashCode() + nanos.hashCode()

	/** Its seconds and nanoseconds, as `1.500000000s`. */
	override fun toString(): String = "$secs.${nanos.toString().padStart(9, '0')}s"

	companion object {
		private const val NANOS = 1_000_000_000u

		/** No time. */
		val ZERO = Duration(0u)

		/** The longest, as Rust's `Duration::MAX`. */
		val MAX = Duration(ULong.MAX_VALUE, NANOS - 1u)

		/** Java's constructor. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		internal fun `of-java`(secs: ULong, nanos: UInt): Duration = Duration(secs, nanos)

		private fun seconds(duration: kotlin.time.Duration): ULong {
			kotlin.require(duration.isFinite() && !duration.isNegative()) { "$duration has no Rust Duration" }
			return duration.inWholeSeconds.toULong()
		}
	}
}

/**
 * A Rust `Option<T>` inside another, whose `None` Kotlin's `T?` would merge with the outer
 * one's: an `Option<Option<T>>` is an `Option<T>?`, null for the outer `None`.
 */
sealed class Option<out T> {
	/** A value. */
	data class Some<out T>(val value: T) : Option<T>()

	/** No value. */
	data object None : Option<kotlin.Nothing>()

	/** The value, or null for [None]. */
	fun getOrNull(): T? = when (this) {
		is Some -> value
		None -> null
	}

	companion object {
		/** [value] as [Some], or [None] for null. */
		@kotlin.jvm.JvmStatic
		fun <T : Any> of(value: T?): Option<T> = if (value == null) None else Some(value)
	}
}

/**
 * A Rust `Result<T, E>` inside another value, such as a `Vec<Result<T, E>>`: a function's own
 * `Err` is thrown instead.
 */
sealed class Result<out T, out E> {
	/** A value. */
	data class Ok<out T>(val value: T) : Result<T, kotlin.Nothing>()

	/** An error. */
	data class Err<out E>(val error: E) : Result<kotlin.Nothing, E>()
}

/** What a function whose Rust error is `()` throws for its `Err`, which holds no value. */
class UnitException : Exception() {
	/** The error, `()`, as each exception of an error holds its own. */
	val error: kotlin.Unit get() = kotlin.Unit

	override val message: String get() = "()"
}

/** A Rust `IpAddr`: an [Ipv4Addr] or an [Ipv6Addr], each of its own family, as Rust keeps it. */
sealed interface IpAddr {
	/** This as a `java.net.InetAddress` of its family: an IPv4-mapped IPv6 one stays IPv6. */
	fun toInetAddress(): java.net.InetAddress

	companion object {
		/** [address] exactly, throwing `IllegalArgumentException` for an IPv6 one with a scope, which Rust's `IpAddr` has no room for. */
		@kotlin.jvm.JvmStatic
		fun of(address: java.net.InetAddress): IpAddr = when (address) {
			is java.net.Inet6Address -> Ipv6Addr(address)
			else -> Ipv4Addr(address.address)
		}
	}
}

/** A Rust `Ipv4Addr`: its 32 bits, the first octet highest, as Rust's `to_bits` has them. */
@kotlin.jvm.JvmInline
value class Ipv4Addr(val bits: UInt) : IpAddr {
	/** The address of [octets], which throws `IllegalArgumentException` unless there are 4. */
	constructor(octets: ByteArray) : this(_octets(octets, 4).let { java.nio.ByteBuffer.wrap(it).getInt().toUInt() })

	/** The address of [a].[b].[c].[d]. */
	constructor(a: UByte, b: UByte, c: UByte, d: UByte) : this((a.toUInt() shl 24) or (b.toUInt() shl 16) or (c.toUInt() shl 8) or d.toUInt())

	/** Its 4 octets. */
	fun octets(): ByteArray = java.nio.ByteBuffer.allocate(4).putInt(bits.toInt()).array()

	override fun toInetAddress(): java.net.InetAddress = java.net.InetAddress.getByAddress(octets())

	/** As Rust prints it: `127.0.0.1`. */
	override fun toString(): String = octets().joinToString(".") { (it.toInt() and 0xff).toString() }

	internal companion object {
		/** Java's constructor of the address of [bits]. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(bits: UInt): Ipv4Addr? = Ipv4Addr(bits)

		/** Java's constructor of the address of [octets], which throws `IllegalArgumentException` unless there are 4. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(octets: ByteArray): Ipv4Addr? = Ipv4Addr(octets)

		/** Java's constructor of the address of [a].[b].[c].[d]. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(a: UByte, b: UByte, c: UByte, d: UByte): Ipv4Addr? = Ipv4Addr(a, b, c, d)

		/** [address]'s bits, as Java reads them. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("bits")
		fun `bits-java`(address: Ipv4Addr?): UInt = address!!.bits

		/** [address]'s octets, as Java reads them. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("octets")
		fun `octets-java`(address: Ipv4Addr?): ByteArray = address!!.octets()
	}
}

/** A Rust `Ipv6Addr`: its 16 octets. */
class Ipv6Addr private constructor(
	/** Its first 8 octets, the first highest. */
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val hi: Long,
	/** Its last 8 octets, the first highest. */
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val lo: Long,
) : IpAddr {
	/** The address of [octets], which throws `IllegalArgumentException` unless there are 16. */
	constructor(octets: ByteArray) : this(java.nio.ByteBuffer.wrap(_octets(octets, 16)))

	/** [address], throwing `IllegalArgumentException` for one with a scope, which Rust's `Ipv6Addr` has no room for. */
	constructor(address: java.net.Inet6Address) : this(_unscoped(address).address)

	private constructor(b: java.nio.ByteBuffer) : this(b.getLong(), b.getLong())

	/** Its 16 octets. */
	fun octets(): ByteArray = java.nio.ByteBuffer.allocate(16).putLong(hi).putLong(lo).array()

	override fun toInetAddress(): java.net.Inet6Address = java.net.Inet6Address.getByAddress(null, octets(), null as java.net.NetworkInterface?)

	override fun equals(other: Any?): Boolean = other is Ipv6Addr && hi == other.hi && lo == other.lo

	override fun hashCode(): Int = 31 * hi.hashCode() + lo.hashCode()

	/** As Rust prints it: the longest run of zero segments, if more than one, as `::`, and an IPv4-mapped one as `::ffff:1.2.3.4`. */
	override fun toString(): String {
		if (hi == 0L && lo ushr 32 == 0xffffL) return "::ffff:${Ipv4Addr(lo.toUInt())}"
		val segments = IntArray(8) { k -> ((if (k < 4) hi else lo) ushr (48 - 16 * (k % 4))).toInt() and 0xffff }
		var (start, len) = 0 to 0
		var at = 0
		while (at < 8) {
			var end = at
			while (end < 8 && segments[end] == 0) end++
			if (end - at > len) {
				start = at
				len = end - at
			}
			at = end + 1
		}
		val hex = { from: Int, until: Int -> (from until until).joinToString(":") { segments[it].toString(16) } }
		return if (len > 1) "${hex(0, start)}::${hex(start + len, 8)}" else hex(0, 8)
	}

	companion object {
		/** The address of its first 8 octets [hi] and its last 8 [lo], each the first highest. */
		@RuntimeApi
		@kotlin.jvm.JvmSynthetic
		fun of(hi: Long, lo: Long): Ipv6Addr = Ipv6Addr(hi, lo)
	}
}

/** A Rust `SocketAddr`: a [SocketAddrV4] or a [SocketAddrV6]. */
sealed interface SocketAddr {
	/** Its port. */
	val port: UShort

	/** This as a `java.net.InetSocketAddress`, throwing `IllegalArgumentException` for an IPv6 one with a flow label, which Java has no room for. */
	fun toInetSocketAddress(): java.net.InetSocketAddress

	companion object {
		/** [address], throwing `IllegalArgumentException` for an unresolved one, which Rust's `SocketAddr` has no form of. */
		@kotlin.jvm.JvmStatic
		fun of(address: java.net.InetSocketAddress): SocketAddr = when (_resolved(address)) {
			is java.net.Inet6Address -> SocketAddrV6(address)
			else -> SocketAddrV4(address)
		}
	}
}

/** A Rust `SocketAddrV4`: an [Ipv4Addr] and a port. */
@kotlin.jvm.JvmInline
value class SocketAddrV4 private constructor(private val bits: Long) : SocketAddr {
	constructor(ip: Ipv4Addr, port: UShort) : this((ip.bits.toLong() shl 16) or port.toLong())

	/** [address], throwing `IllegalArgumentException` unless it is resolved and IPv4. */
	constructor(address: java.net.InetSocketAddress) : this(
		Ipv4Addr((_resolved(address) as? java.net.Inet4Address ?: throw kotlin.IllegalArgumentException("$address is not IPv4")).address),
		address.port.toUShort(),
	)

	val ip: Ipv4Addr get() = Ipv4Addr((bits ushr 16).toUInt())

	override val port: UShort get() = bits.toUShort()

	override fun toInetSocketAddress(): java.net.InetSocketAddress = java.net.InetSocketAddress(ip.toInetAddress(), port.toInt())

	/** As Rust prints it: `127.0.0.1:443`. */
	override fun toString(): String = "$ip:$port"

	internal companion object {
		/** Java's constructor of [ip] and [port]. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(ip: Ipv4Addr?, port: UShort): SocketAddrV4? = SocketAddrV4(ip!!, port)

		/** Java's constructor of [address], throwing `IllegalArgumentException` unless it is resolved and IPv4. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(address: java.net.InetSocketAddress): SocketAddrV4? = SocketAddrV4(address)

		/** [address]'s address, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("ip")
		fun `ip-java`(address: SocketAddrV4?): Ipv4Addr? = address!!.ip

		/** [address]'s port, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("port")
		fun `port-java`(address: SocketAddrV4?): UShort = address!!.port
	}
}

/** A Rust `SocketAddrV6`: an [Ipv6Addr], a port, a flow label, and a scope, which Java keeps no flow label of. */
class SocketAddrV6(
	val ip: Ipv6Addr,
	override val port: UShort,
	@get:kotlin.jvm.JvmName("getFlowinfo") val flowinfo: UInt = 0u,
	@get:kotlin.jvm.JvmName("getScopeId") val scopeId: UInt = 0u,
) : SocketAddr {
	/** [address], with no flow label, throwing `IllegalArgumentException` unless it is resolved and IPv6. */
	constructor(address: java.net.InetSocketAddress) : this(
		(_resolved(address) as? java.net.Inet6Address ?: throw kotlin.IllegalArgumentException("$address is not IPv6")).let { Ipv6Addr(it.address) },
		address.port.toUShort(),
		0u,
		(address.address as java.net.Inet6Address).scopeId.toUInt(),
	)

	override fun toInetSocketAddress(): java.net.InetSocketAddress {
		kotlin.require(flowinfo == 0u) { "$this has a flow label, which a java.net.InetSocketAddress has no room for" }
		// Java takes a scope of an `Int` and ignores a negative one.
		kotlin.require(scopeId <= Int.MAX_VALUE.toUInt()) { "$this has a scope past Int.MAX_VALUE, which a java.net.Inet6Address has no room for" }
		val ip = when (scopeId) {
			0u -> ip.toInetAddress()
			else -> java.net.Inet6Address.getByAddress(null, ip.octets(), scopeId.toInt())
		}
		return java.net.InetSocketAddress(ip, port.toInt())
	}

	override fun equals(other: Any?): Boolean =
		other is SocketAddrV6 && ip == other.ip && port == other.port && flowinfo == other.flowinfo && scopeId == other.scopeId

	override fun hashCode(): Int = ((ip.hashCode() * 31 + port.hashCode()) * 31 + flowinfo.hashCode()) * 31 + scopeId.hashCode()

	/** As Rust prints it: `[::1%3]:443`, its scope shown unless 0, its flow label never. */
	override fun toString(): String = if (scopeId == 0u) "[$ip]:$port" else "[$ip%$scopeId]:$port"

	internal companion object {
		/** Java's constructor of each field. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(ip: Ipv6Addr, port: UShort, flowinfo: UInt, scopeId: UInt): SocketAddrV6 = SocketAddrV6(ip, port, flowinfo, scopeId)

		/** [address]'s port, as Java reads it: Kotlin mangles the getter, which overrides [SocketAddr]'s, so takes no `@JvmName`. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("port")
		fun `port-java`(address: SocketAddrV6): UShort = address.port
	}
}

/**
 * A Rust `PathBuf`: the bytes the OS holds a path as, any bytes on Unix and WTF-8 on Windows,
 * so it holds every path exactly, where a `String` holds only one that is UTF-8.
 */
class PathBuf private constructor(bytes: ByteArray, given: Boolean) {
	/** Its bytes, uncopied: Rust's own are kept as they are, and a caller's copied, so they never change. */
	@RuntimeApi
	@get:kotlin.jvm.JvmSynthetic
	val bytes: ByteArray = if (given) bytes.copyOf() else bytes

	init {
		_valid(!given || !_windows || _wtf8(bytes)) { "a path that is not WTF-8 has no Windows form" }
	}

	/** The path of the OS's [bytes], copied: on Windows they must be WTF-8, else it throws [InvalidValueException]. */
	constructor(bytes: ByteArray) : this(bytes, true)

	/** The path [path] spells, throwing `IllegalArgumentException` for a lone surrogate, which UTF-8 has no form of. */
	constructor(path: String) : this(_utf8(path), false)

	/** Its bytes, copied. */
	fun toByteArray(): ByteArray = bytes.copyOf()

	/** Its text, throwing `IllegalArgumentException` where its bytes are not UTF-8. */
	fun toText(): String = try {
		bytes.decodeToString(throwOnInvalidSequence = true)
	} catch (e: java.nio.charset.CharacterCodingException) {
		throw kotlin.IllegalArgumentException("$this is not UTF-8", e)
	}

	/** This as a `java.nio.file.Path`, throwing `IllegalArgumentException` where its bytes are not UTF-8. Android has `java.nio.file` from API 26. */
	fun toPath(): java.nio.file.Path = java.nio.file.Paths.get(toText())

	override fun equals(other: Any?): Boolean = other is PathBuf && bytes.contentEquals(other.bytes)

	override fun hashCode(): Int = bytes.contentHashCode()

	/** Its text, as Rust's `display` shows it: what is not UTF-8 as U+FFFD. */
	override fun toString(): String = bytes.decodeToString()

	companion object {
		/** The path of bytes Rust returned, kept without a copy. */
		@RuntimeApi
		@kotlin.jvm.JvmSynthetic
		fun of(bytes: ByteArray): PathBuf = PathBuf(bytes, false)
	}
}

/**
 * Rust's text: its UTF-8, which a `String` converts to only where it holds no lone surrogate,
 * as Rust's text never does, so a call taking one checks and encodes nothing. `Str(String)`
 * checks it once, as it is made, and `toString()` gives the `String` back.
 */
class Str private constructor(bytes: ByteArray, given: Boolean) : kotlin.Comparable<Str>, Arg<Str> {
	/** Its UTF-8, uncopied: Rust's own are kept as they are, and a caller's copied, so they never change. */
	@RuntimeApi
	@get:kotlin.jvm.JvmSynthetic
	val bytes: ByteArray = if (given) bytes.copyOf() else bytes

	init {
		_valid(!given || _isUtf8(this.bytes)) { "bytes that are not UTF-8 are no Rust text" }
	}

	/** [text], throwing `IllegalArgumentException` for a lone surrogate, which UTF-8 has no form of. */
	constructor(text: String) : this(_utf8(text), false)

	/** The text of [utf8], copied, throwing `IllegalArgumentException` unless it is UTF-8. */
	constructor(utf8: ByteArray) : this(utf8, true)

	/** Its length in bytes, as Rust's `len`. */
	val size: Int get() = bytes.size

	/** Its UTF-8, copied. */
	fun toByteArray(): ByteArray = bytes.copyOf()

	override fun toString(): String = bytes.decodeToString()

	override fun equals(other: Any?): Boolean = other is Str && bytes.contentEquals(other.bytes)

	override fun hashCode(): Int = bytes.contentHashCode()

	/** Rust's order of text: by its bytes, each unsigned. */
	override fun compareTo(other: Str): Int {
		val n = kotlin.math.min(bytes.size, other.bytes.size)
		for (k in 0 until n) {
			val c = (bytes[k].toInt() and 0xff) - (other.bytes[k].toInt() and 0xff)
			if (c != 0) return c
		}
		return bytes.size - other.bytes.size
	}

	companion object {
		/** The text of UTF-8 Rust returned, kept without a copy or a check. */
		@RuntimeApi
		@kotlin.jvm.JvmSynthetic
		fun of(bytes: ByteArray): Str = Str(bytes, false)
	}
}

/** Text to intern permanently in each receiving library. */
class StaticStr(text: Str) {
	/** The checked text's UTF-8 for the binding. */
	@RuntimeApi
	@get:kotlin.jvm.JvmSynthetic
	val bytes: ByteArray = text.bytes

	constructor(text: String) : this(Str(text))
}

/** An immutable snapshot for permanent interning in each receiving library. */
class StaticBytes(bytes: ByteArray) {
	/** The private snapshot for the binding. */
	@RuntimeApi
	@get:kotlin.jvm.JvmSynthetic
	val bytes: ByteArray = bytes.copyOf()
}

/**
 * A Rust `char`: a Unicode scalar value, a code point that is no surrogate, which a Kotlin
 * `Char` cannot hold past the BMP. Made, it throws `IllegalArgumentException` for any other.
 */
@kotlin.jvm.JvmInline
value class Scalar(val value: Int) : kotlin.Comparable<Scalar> {
	init {
		_valid(value.toUInt() <= 0x10ffffu && value ushr 11 != 0x1b) { "$value is no Unicode scalar value, as a Rust char is" }
	}

	/** The scalar of [char], throwing `IllegalArgumentException` for a surrogate. */
	constructor(char: Char) : this(char.code)

	override fun compareTo(other: Scalar): Int = value.compareTo(other.value)

	/** Its one character, of one or two `Char`s. */
	override fun toString(): String = String(java.lang.Character.toChars(value))

	internal companion object {
		/** Java's constructor, throwing `IllegalArgumentException` unless [value] is a Unicode scalar value. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(value: Int): Scalar? = Scalar(value)

		/** [scalar]'s code point, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		fun `value-java`(scalar: Scalar?): Int = scalar!!.value
	}
}

/**
 * A Rust `usize`: a `ULong` no wider than the process's pointers, which its native libraries,
 * of one width, take. Made past that, as on a 32-bit target, it throws `IllegalArgumentException`.
 */
@kotlin.jvm.JvmInline
value class USize(val value: ULong) : kotlin.Comparable<USize> {
	init {
		_valid(value <= _Width.USIZE_MAX) { "$value is out of range for this target's usize" }
	}

	override fun compareTo(other: USize): Int = value.compareTo(other.value)

	override fun toString(): String = value.toString()

	companion object {
		/** The least, 0. */
		val MIN: USize = USize(0uL)

		/** The most, as Rust's `usize::MAX` on the process's target. */
		val MAX: USize = USize(_Width.USIZE_MAX)

		/** Java's constructor, of [value]'s bits, throwing `IllegalArgumentException` past [MAX]. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		internal fun `of-java`(value: ULong): USize? = USize(value)

		/** [size]'s bits, as Java reads them. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		internal fun `value-java`(size: USize?): ULong = size!!.value
	}
}

/**
 * A Rust `isize`: a `Long` no wider than the process's pointers, as [USize] is. Made past
 * that, it throws `IllegalArgumentException`.
 */
@kotlin.jvm.JvmInline
value class ISize(val value: Long) : kotlin.Comparable<ISize> {
	init {
		_valid(value <= _Width.ISIZE_MAX && value >= -_Width.ISIZE_MAX - 1) { "$value is out of range for this target's isize" }
	}

	override fun compareTo(other: ISize): Int = value.compareTo(other.value)

	override fun toString(): String = value.toString()

	companion object {
		/** The least, as Rust's `isize::MIN` on the process's target. */
		val MIN: ISize = ISize(-_Width.ISIZE_MAX - 1)

		/** The most, as Rust's `isize::MAX` on the process's target. */
		val MAX: ISize = ISize(_Width.ISIZE_MAX)

		/** Java's constructor, throwing `IllegalArgumentException` out of range. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		internal fun `of-java`(value: Long): ISize? = ISize(value)

		/** [size]'s value, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		internal fun `value-java`(size: ISize?): Long = size!!.value
	}
}

/**
 * A Rust `u128`: a `BigInteger` from 0 through 2^128 - 1, which, made out of that range, throws
 * [InvalidValueException]. A class rather than a value class, so Java, which would see a value
 * class as the `BigInteger` it holds, passes only one that was checked.
 */
class U128(val value: java.math.BigInteger) : kotlin.Comparable<U128> {
	init {
		_valid(value.signum() >= 0 && value.bitLength() <= 128) { "$value is out of range for Rust's u128" }
	}

	/** The `u128` of [value]'s bits. */
	constructor(value: ULong) : this(java.math.BigInteger(value.toString()))

	override fun compareTo(other: U128): Int = value.compareTo(other.value)

	override fun equals(other: Any?): Boolean = other is U128 && other.value == value

	override fun hashCode(): Int = value.hashCode()

	override fun toString(): String = value.toString()

	companion object {
		/** The least, 0. */
		@kotlin.jvm.JvmField
		val MIN: U128 = U128(java.math.BigInteger.ZERO)

		/** The most, 2^128 - 1. */
		@kotlin.jvm.JvmField
		val MAX: U128 = U128(java.math.BigInteger.ONE.shiftLeft(128).subtract(java.math.BigInteger.ONE))

		/** The `u128` of its [lo] and [hi] 64 bits, as Rust returns one. */
		@RuntimeApi
		@kotlin.jvm.JvmSynthetic
		fun of(lo: Long, hi: Long): U128 = U128(java.math.BigInteger(1, java.nio.ByteBuffer.allocate(16).putLong(hi).putLong(lo).array()))
	}
}

/**
 * A Rust `i128`: a `BigInteger` from -2^127 through 2^127 - 1, which, made out of that range,
 * throws [InvalidValueException]. A class, as [U128] is.
 */
class I128(val value: java.math.BigInteger) : kotlin.Comparable<I128> {
	init {
		_valid(value.bitLength() <= 127) { "$value is out of range for Rust's i128" }
	}

	/** The `i128` of [value]. */
	constructor(value: Long) : this(java.math.BigInteger.valueOf(value))

	override fun compareTo(other: I128): Int = value.compareTo(other.value)

	override fun equals(other: Any?): Boolean = other is I128 && other.value == value

	override fun hashCode(): Int = value.hashCode()

	override fun toString(): String = value.toString()

	companion object {
		/** The least, -2^127. */
		@kotlin.jvm.JvmField
		val MIN: I128 = I128(java.math.BigInteger.ONE.shiftLeft(127).negate())

		/** The most, 2^127 - 1. */
		@kotlin.jvm.JvmField
		val MAX: I128 = I128(java.math.BigInteger.ONE.shiftLeft(127).subtract(java.math.BigInteger.ONE))

		/** The `i128` of its [lo] and [hi] 64 bits, two's complement, as Rust returns one. */
		@RuntimeApi
		@kotlin.jvm.JvmSynthetic
		fun of(lo: Long, hi: Long): I128 = I128(java.math.BigInteger(java.nio.ByteBuffer.allocate(16).putLong(hi).putLong(lo).array()))
	}
}

/** A Rust `NonZero<u8>`: a `UByte` that is never zero, which, made, throws `IllegalArgumentException`. */
@kotlin.jvm.JvmInline
value class NonZeroU8(val value: UByte) : kotlin.Comparable<NonZeroU8> {
	init {
		_valid(value != 0u.toUByte()) { "zero is no NonZero" }
	}

	override fun compareTo(other: NonZeroU8): Int = value.compareTo(other.value)

	override fun toString(): String = value.toString()

	internal companion object {
		/** Java's constructor, throwing `IllegalArgumentException` for zero. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(value: UByte): NonZeroU8? = NonZeroU8(value)

		/** [nonZero]'s value, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		fun `value-java`(nonZero: NonZeroU8?): UByte = nonZero!!.value
	}
}

/** A Rust `NonZero<u16>`: a `UShort` that is never zero, which, made, throws `IllegalArgumentException`. */
@kotlin.jvm.JvmInline
value class NonZeroU16(val value: UShort) : kotlin.Comparable<NonZeroU16> {
	init {
		_valid(value != 0u.toUShort()) { "zero is no NonZero" }
	}

	override fun compareTo(other: NonZeroU16): Int = value.compareTo(other.value)

	override fun toString(): String = value.toString()

	internal companion object {
		/** Java's constructor, throwing `IllegalArgumentException` for zero. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(value: UShort): NonZeroU16? = NonZeroU16(value)

		/** [nonZero]'s value, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		fun `value-java`(nonZero: NonZeroU16?): UShort = nonZero!!.value
	}
}

/** A Rust `NonZero<u32>`: a `UInt` that is never zero, which, made, throws `IllegalArgumentException`. */
@kotlin.jvm.JvmInline
value class NonZeroU32(val value: UInt) : kotlin.Comparable<NonZeroU32> {
	init {
		_valid(value != 0u) { "zero is no NonZero" }
	}

	override fun compareTo(other: NonZeroU32): Int = value.compareTo(other.value)

	override fun toString(): String = value.toString()

	internal companion object {
		/** Java's constructor, throwing `IllegalArgumentException` for zero. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(value: UInt): NonZeroU32? = NonZeroU32(value)

		/** [nonZero]'s value, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		fun `value-java`(nonZero: NonZeroU32?): UInt = nonZero!!.value
	}
}

/** A Rust `NonZero<u64>`: a `ULong` that is never zero, which, made, throws `IllegalArgumentException`. */
@kotlin.jvm.JvmInline
value class NonZeroU64(val value: ULong) : kotlin.Comparable<NonZeroU64> {
	init {
		_valid(value != 0uL) { "zero is no NonZero" }
	}

	override fun compareTo(other: NonZeroU64): Int = value.compareTo(other.value)

	override fun toString(): String = value.toString()

	internal companion object {
		/** Java's constructor, throwing `IllegalArgumentException` for zero. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(value: ULong): NonZeroU64? = NonZeroU64(value)

		/** [nonZero]'s value, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		fun `value-java`(nonZero: NonZeroU64?): ULong = nonZero!!.value
	}
}

/** A Rust `NonZero<usize>`: a `USize` that is never zero, which, made, throws `IllegalArgumentException`. */
@kotlin.jvm.JvmInline
value class NonZeroUSize(val value: USize) : kotlin.Comparable<NonZeroUSize> {
	init {
		_valid(value.value != 0uL) { "zero is no NonZero" }
	}

	override fun compareTo(other: NonZeroUSize): Int = value.compareTo(other.value)

	override fun toString(): String = value.toString()

	internal companion object {
		/** Java's constructor, throwing `IllegalArgumentException` for zero. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(value: USize?): NonZeroUSize? = NonZeroUSize(value!!)

		/** [nonZero]'s value, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		fun `value-java`(nonZero: NonZeroUSize?): USize? = nonZero!!.value
	}
}

/**
 * A Rust `NonZero<u128>`: a [U128] that is never zero, which, made, throws [InvalidValueException].
 * A class, as [U128] is.
 */
class NonZeroU128(val value: U128) : kotlin.Comparable<NonZeroU128> {
	init {
		_valid(value.value.signum() != 0) { "zero is no NonZero" }
	}

	override fun compareTo(other: NonZeroU128): Int = value.compareTo(other.value)

	override fun equals(other: Any?): Boolean = other is NonZeroU128 && other.value == value

	override fun hashCode(): Int = value.hashCode()

	override fun toString(): String = value.toString()
}

/** A Rust `NonZero<i8>`: a `Byte` that is never zero, which, made, throws `IllegalArgumentException`. */
@kotlin.jvm.JvmInline
value class NonZeroI8(val value: Byte) : kotlin.Comparable<NonZeroI8> {
	init {
		_valid(value != 0.toByte()) { "zero is no NonZero" }
	}

	override fun compareTo(other: NonZeroI8): Int = value.compareTo(other.value)

	override fun toString(): String = value.toString()

	internal companion object {
		/** Java's constructor, throwing `IllegalArgumentException` for zero. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(value: Byte): NonZeroI8? = NonZeroI8(value)

		/** [nonZero]'s value, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		fun `value-java`(nonZero: NonZeroI8?): Byte = nonZero!!.value
	}
}

/** A Rust `NonZero<i16>`: a `Short` that is never zero, which, made, throws `IllegalArgumentException`. */
@kotlin.jvm.JvmInline
value class NonZeroI16(val value: Short) : kotlin.Comparable<NonZeroI16> {
	init {
		_valid(value != 0.toShort()) { "zero is no NonZero" }
	}

	override fun compareTo(other: NonZeroI16): Int = value.compareTo(other.value)

	override fun toString(): String = value.toString()

	internal companion object {
		/** Java's constructor, throwing `IllegalArgumentException` for zero. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(value: Short): NonZeroI16? = NonZeroI16(value)

		/** [nonZero]'s value, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		fun `value-java`(nonZero: NonZeroI16?): Short = nonZero!!.value
	}
}

/** A Rust `NonZero<i32>`: a `Int` that is never zero, which, made, throws `IllegalArgumentException`. */
@kotlin.jvm.JvmInline
value class NonZeroI32(val value: Int) : kotlin.Comparable<NonZeroI32> {
	init {
		_valid(value != 0) { "zero is no NonZero" }
	}

	override fun compareTo(other: NonZeroI32): Int = value.compareTo(other.value)

	override fun toString(): String = value.toString()

	internal companion object {
		/** Java's constructor, throwing `IllegalArgumentException` for zero. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(value: Int): NonZeroI32? = NonZeroI32(value)

		/** [nonZero]'s value, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		fun `value-java`(nonZero: NonZeroI32?): Int = nonZero!!.value
	}
}

/** A Rust `NonZero<i64>`: a `Long` that is never zero, which, made, throws `IllegalArgumentException`. */
@kotlin.jvm.JvmInline
value class NonZeroI64(val value: Long) : kotlin.Comparable<NonZeroI64> {
	init {
		_valid(value != 0L) { "zero is no NonZero" }
	}

	override fun compareTo(other: NonZeroI64): Int = value.compareTo(other.value)

	override fun toString(): String = value.toString()

	internal companion object {
		/** Java's constructor, throwing `IllegalArgumentException` for zero. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(value: Long): NonZeroI64? = NonZeroI64(value)

		/** [nonZero]'s value, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		fun `value-java`(nonZero: NonZeroI64?): Long = nonZero!!.value
	}
}

/** A Rust `NonZero<isize>`: a `ISize` that is never zero, which, made, throws `IllegalArgumentException`. */
@kotlin.jvm.JvmInline
value class NonZeroISize(val value: ISize) : kotlin.Comparable<NonZeroISize> {
	init {
		_valid(value.value != 0L) { "zero is no NonZero" }
	}

	override fun compareTo(other: NonZeroISize): Int = value.compareTo(other.value)

	override fun toString(): String = value.toString()

	internal companion object {
		/** Java's constructor, throwing `IllegalArgumentException` for zero. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("of")
		fun `of-java`(value: ISize?): NonZeroISize? = NonZeroISize(value!!)

		/** [nonZero]'s value, as Java reads it. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("value")
		fun `value-java`(nonZero: NonZeroISize?): ISize? = nonZero!!.value
	}
}

/**
 * A Rust `NonZero<i128>`: a [I128] that is never zero, which, made, throws [InvalidValueException].
 * A class, as [I128] is.
 */
class NonZeroI128(val value: I128) : kotlin.Comparable<NonZeroI128> {
	init {
		_valid(value.value.signum() != 0) { "zero is no NonZero" }
	}

	override fun compareTo(other: NonZeroI128): Int = value.compareTo(other.value)

	override fun equals(other: Any?): Boolean = other is NonZeroI128 && other.value == value

	override fun hashCode(): Int = value.hashCode()

	override fun toString(): String = value.toString()
}

/**
 * A value Rust's type cannot hold, refused as the runtime's type of it, such as a [Str],
 * [Scalar], `NonZero`, [USize], [ISize], [U128], [I128], or [PathBuf], is made. Thrown out of a closure or trait method
 * Rust called, it unwinds Rust to the Kotlin call that reached it, which throws it on, as
 * the value had no Rust form to return.
 */
class InvalidValueException(message: String) : kotlin.IllegalArgumentException(message)

/** Throws [InvalidValueException] of [message] unless [valid]. */
internal inline fun _valid(valid: Boolean, message: () -> String) {
	if (!valid) throw InvalidValueException(message())
}

/** [octets], throwing `IllegalArgumentException` unless there are [n]. */
internal fun _octets(octets: ByteArray, n: Int): ByteArray {
	kotlin.require(octets.size == n) { "${octets.size} octets, not $n" }
	return octets
}

/** The address of [address], throwing `IllegalArgumentException` for an unresolved one. */
internal fun _resolved(address: java.net.InetSocketAddress): java.net.InetAddress =
	address.address ?: throw kotlin.IllegalArgumentException("$address is unresolved, which Rust's SocketAddr has no form of")

/** [address], throwing `IllegalArgumentException` for one with a scope. */
internal fun _unscoped(address: java.net.Inet6Address): java.net.Inet6Address {
	kotlin.require(address.scopeId == 0 && address.scopedInterface == null) { "$address has a scope, which Rust's Ipv6Addr has no room for" }
	return address
}

/** [text]'s UTF-8, throwing [InvalidValueException] for a lone surrogate, which UTF-8 has no form of. */
internal fun _utf8(text: String): ByteArray = try {
	text.encodeToByteArray(throwOnInvalidSequence = true)
} catch (e: java.nio.charset.CharacterCodingException) {
	throw InvalidValueException("a String with a lone surrogate has no UTF-8, as Rust's text is")
}

/** Whether the library runs on Windows, whose paths Rust holds as WTF-8. */
internal val _windows: Boolean = java.io.File.separatorChar == '\\'

/**
 * Whether [bytes] are WTF-8, as Rust encodes a Windows path: UTF-8, but for a surrogate
 * alone, encoded as a scalar would be, though never a lead then a trail.
 */
internal fun _wtf8(bytes: ByteArray): Boolean {
	var at = 0
	var lead = false
	while (at < bytes.size) {
		val b = bytes[at].toInt() and 0xff
		val (n, min) = when {
			b < 0x80 -> 1 to 0
			b in 0xc2..0xdf -> 2 to 0x80
			b in 0xe0..0xef -> 3 to 0x800
			b in 0xf0..0xf4 -> 4 to 0x10000
			else -> return false
		}
		if (at + n > bytes.size) return false
		var c = if (n == 1) b else b and (0x7f shr n)
		for (k in 1 until n) {
			val next = bytes[at + k].toInt() and 0xff
			if (next and 0xc0 != 0x80) return false
			c = (c shl 6) or (next and 0x3f)
		}
		if (c < min || c > 0x10ffff) return false
		val surrogate = c in 0xd800..0xdfff
		if (surrogate && c >= 0xdc00 && lead) return false
		lead = surrogate && c < 0xdc00
		at += n
	}
	return true
}

/** Whether [bytes] are UTF-8, as Rust's text is. */
internal fun _isUtf8(bytes: ByteArray): Boolean = try {
	bytes.decodeToString(throwOnInvalidSequence = true)
	true
} catch (e: java.nio.charset.CharacterCodingException) {
	false
}

/**
 * The process's pointer width, which its native libraries share: Android's own answer on ART,
 * and the JVM's data model elsewhere, as HotSpot, OpenJ9, and GraalVM report it. An object of
 * its own, so a JVM that reports none fails only `USize` and `ISize`, not the file's other helpers.
 */
internal object _Width {
	// Each subject is declared the `String?` it is: android.jar marks `getProperty` nullable,
	// and kotlinc warns of a `when` over a subject it only infers so, even one with an `else`.
	private val bits: Int = when (val vm: String? = System.getProperty("java.vm.name")) {
		"Dalvik" -> if (java.lang.Class.forName("android.os.Process").getMethod("is64Bit").invoke(null) as Boolean) 64 else 32
		else -> when (val model: String? = System.getProperty("sun.arch.data.model")) {
			"64" -> 64
			"32" -> 32
			else -> throw kotlin.UnsupportedOperationException("the JVM reports no pointer width, sun.arch.data.model being $model")
		}
	}

	/** The most a `usize` holds on the process's target. */
	val USIZE_MAX: ULong = if (bits == 64) ULong.MAX_VALUE else UInt.MAX_VALUE.toULong()

	/** The most an `isize` holds on the process's target, whose least is one less than its negation. */
	val ISIZE_MAX: Long = (USIZE_MAX shr 1).toLong()
}

/**
 * Equality as Rust's `==` has it, apart from the exported functions, which a nested object's
 * members never overload.
 */
@RuntimeApi
object Eq {
	/**
	 * Whether [a] and [b] are equal as Rust's `==` compares them: primitive arrays, lists, and
	 * tuples by their contents, maps by their keys' `equals` and their values' contents, and
	 * floats by IEEE `==`, so NaN equals nothing and -0.0 equals 0.0, where `equals` and
	 * `contentEquals` compare a float's bits. A set's items are keys, which `equals` compares
	 * as Rust does.
	 */
	fun same(a: Any?, b: Any?): Boolean = when {
		a is Float && b is Float -> a == b
		a is Double && b is Double -> a == b
		a is kotlin.collections.List<*> && b is kotlin.collections.List<*> -> a.size == b.size && a.indices.all { same(a[it], b[it]) }
		a is kotlin.Pair<*, *> && b is kotlin.Pair<*, *> -> same(a.first, b.first) && same(a.second, b.second)
		a is kotlin.Triple<*, *, *> && b is kotlin.Triple<*, *, *> -> same(a.first, b.first) && same(a.second, b.second) && same(a.third, b.third)
		a is kotlin.collections.Map<*, *> && b is kotlin.collections.Map<*, *> -> a.size == b.size && a.all { (k, v) -> b.containsKey(k) && same(v, b[k]) }
		a is rust2.std.Option.Some<*> && b is rust2.std.Option.Some<*> -> same(a.value, b.value)
		a is rust2.std.Result.Ok<*> && b is rust2.std.Result.Ok<*> -> same(a.value, b.value)
		a is rust2.std.Result.Err<*> && b is rust2.std.Result.Err<*> -> same(a.error, b.error)
		a is FloatArray && b is FloatArray -> a.size == b.size && a.indices.all { a[it] == b[it] }
		a is DoubleArray && b is DoubleArray -> a.size == b.size && a.indices.all { a[it] == b[it] }
		a is ByteArray && b is ByteArray -> a.contentEquals(b)
		a is ShortArray && b is ShortArray -> a.contentEquals(b)
		a is IntArray && b is IntArray -> a.contentEquals(b)
		a is LongArray && b is LongArray -> a.contentEquals(b)
		a is UByteArray && b is UByteArray -> a.contentEquals(b)
		a is UShortArray && b is UShortArray -> a.contentEquals(b)
		a is UIntArray && b is UIntArray -> a.contentEquals(b)
		a is ULongArray && b is ULongArray -> a.contentEquals(b)
		else -> a == b
	}

	/** A float's hash agreeing with [same]: -0.0 hashes as 0.0. */
	private fun floatHash(v: Float): Int = if (v == 0.0f) 0 else v.hashCode()

	private fun doubleHash(v: Double): Int = if (v == 0.0) 0 else v.hashCode()

	/** The hash of a class of [fields], agreeing with [same], as a list of them hashes. */
	fun hashOf(vararg fields: Any?): Int = fields.fold(1) { h, v -> 31 * h + hash(v) }

	/** A hash agreeing with [same]. */
	fun hash(a: Any?): Int = when (a) {
		is Float -> floatHash(a)
		is Double -> doubleHash(a)
		is kotlin.collections.List<*> -> a.fold(1) { h, v -> 31 * h + hash(v) }
		is kotlin.Pair<*, *> -> 31 * hash(a.first) + hash(a.second)
		is kotlin.Triple<*, *, *> -> 31 * (31 * hash(a.first) + hash(a.second)) + hash(a.third)
		// Of no order, as a map's own hash: the sum of each entry's.
		is kotlin.collections.Map<*, *> -> a.entries.sumOf { (k, v) -> (k?.hashCode() ?: 0) xor hash(v) }
		is rust2.std.Option.Some<*> -> 31 + hash(a.value)
		is rust2.std.Result.Ok<*> -> 31 + hash(a.value)
		is rust2.std.Result.Err<*> -> 62 + hash(a.error)
		is FloatArray -> a.fold(1) { h, v -> 31 * h + floatHash(v) }
		is DoubleArray -> a.fold(1) { h, v -> 31 * h + doubleHash(v) }
		is ByteArray -> a.contentHashCode()
		is ShortArray -> a.contentHashCode()
		is IntArray -> a.contentHashCode()
		is LongArray -> a.contentHashCode()
		is UByteArray -> a.contentHashCode()
		is UShortArray -> a.contentHashCode()
		is UIntArray -> a.contentHashCode()
		is ULongArray -> a.contentHashCode()
		else -> a?.hashCode() ?: 0
	}

	/** Snapshot values with Rust key equality while retaining handles by reference. */
	fun keySnapshot(value: Any?): KeySnapshot = when (value) {
		is Keyable -> value.__keySnapshot()
		is Float, is Double, is FloatArray, is DoubleArray, is Map<*, *>, is Set<*> ->
			throw InvalidValueException("not a Rust hash key")
		is Bytes -> KeySnapshot(Bytes(value.toByteArray()))
		is ByteArray -> KeySnapshot(value.copyOf())
		is ShortArray -> KeySnapshot(value.copyOf())
		is IntArray -> KeySnapshot(value.copyOf())
		is LongArray -> KeySnapshot(value.copyOf())
		is UByteArray -> KeySnapshot(value.copyOf())
		is UShortArray -> KeySnapshot(value.copyOf())
		is UIntArray -> KeySnapshot(value.copyOf())
		is ULongArray -> KeySnapshot(value.copyOf())
		is List<*> -> {
			val items = value.map { keySnapshot(it) }
			KeySnapshot(items.map { it.raw }, items.map { it.eqKey }, items.any { it.hasHandle })
		}
		is Pair<*, *> -> composite(Pair::class.java, listOf(value.first, value.second)) { it[0] to it[1] }
		is Triple<*, *, *> -> composite(Triple::class.java, listOf(value.first, value.second, value.third)) { Triple(it[0], it[1], it[2]) }
		is Option.Some<*> -> composite(Option.Some::class.java, listOf(value.value)) { Option.Some(it[0]) }
		is Result.Ok<*> -> composite(Result.Ok::class.java, listOf(value.value)) { Result.Ok(it[0]) }
		is Result.Err<*> -> composite(Result.Err::class.java, listOf(value.error)) { Result.Err(it[0]) }
		else -> KeySnapshot(value, value, (value as? HandleBearing)?.__hasHandle ?: false)
	}

	/** Rebuild containers without invoking Rust Clone on their handles. */
	fun keyClone(raw: Any?): Any? = when (raw) {
		is Float, is Double -> raw
		is FloatArray -> raw.copyOf()
		is DoubleArray -> raw.copyOf()
		is Keyable -> raw.__keyClone()
		is List<*> -> raw.map { keyClone(it) }
		is Pair<*, *> -> keyClone(raw.first) to keyClone(raw.second)
		is Triple<*, *, *> -> Triple(keyClone(raw.first), keyClone(raw.second), keyClone(raw.third))
		is Option.Some<*> -> Option.Some(keyClone(raw.value))
		is Result.Ok<*> -> Result.Ok(keyClone(raw.value))
		is Result.Err<*> -> Result.Err(keyClone(raw.error))
		else -> keySnapshot(raw).raw
	}

	/** Preserve field order and distinguish unrelated classes with the same fields. */
	fun composite(tag: Class<*>, fields: List<Any?>, rebuild: (List<Any?>) -> Any?): KeySnapshot {
		val parts = fields.map { keySnapshot(it) }
		return KeySnapshot(rebuild(parts.map { it.raw }), tag to parts.map { it.eqKey }, parts.any { it.hasHandle })
	}

	fun sameKey(a: Any?, b: Any?): Boolean = same(a, b)
	fun hashKey(a: Any?): Int = hash(a)

	/** Reject mutable payloads at a boundary that requires an explicit Key. */
	fun member(value: Any?): Boolean = when (value) {
		is List<*>, is Bytes, is ByteArray, is ShortArray, is IntArray, is LongArray,
		is UByteArray, is UShortArray, is UIntArray, is ULongArray, is PathBuf ->
			throw InvalidValueException("expected an immutable key")
		is Pair<*, *> -> member(value.first) or member(value.second)
		is Triple<*, *, *> -> member(value.first) or member(value.second) or member(value.third)
		is Option.Some<*> -> member(value.value)
		is Result.Ok<*> -> member(value.value)
		is Result.Err<*> -> member(value.error)
		else -> keySnapshot(value).hasHandle
	}
}

/** A key that can depend on a live Rust handle from any export. */
@RuntimeApi
interface HandleBearing {
	val __hasHandle: Boolean get() = true
}

/** A generated value whose Rust key needs a snapshot. */
@RuntimeApi
interface Keyable {
	fun __keySnapshot(): KeySnapshot
	/** Copy a validated payload without re-running its native conversions. */
	fun __keyClone(): Any? = this
}

/** A copied payload and its Rust equality view. */
@RuntimeApi
class KeySnapshot(val raw: Any?, val eqKey: Any? = raw, val hasHandle: Boolean = false) {
	/** Replace structural equality by a type's own Rust implementations. */
	@Suppress("UNCHECKED_CAST")
	fun <T> custom(tag: Class<T>, eq: (T, T) -> Boolean, hash: (T) -> Int): KeySnapshot =
		KeySnapshot(raw, Custom(tag, raw as T, eq, hash), hasHandle)

	private class Custom<T>(val tag: Class<T>, val raw: T, val eq: (T, T) -> Boolean, val hash: (T) -> Int) {
		@Suppress("UNCHECKED_CAST")
		override fun equals(other: Any?): Boolean = other is Custom<*> && tag == other.tag && eq(raw, other.raw as T)
		override fun hashCode(): Int = hash(raw)
	}
}

/** A Rust key copied at construction. Owning calls can move the shared handles it contains. */
class Key<T>(value: T) : HandleBearing {
	private val snapshot = Eq.keySnapshot(value)
	@RuntimeApi
	@get:kotlin.jvm.JvmSynthetic
	@Suppress("UNCHECKED_CAST")
	val raw: T get() = snapshot.raw as T
	@RuntimeApi
	override val __hasHandle: Boolean get() = snapshot.hasHandle
	// A nested PathKey may be on its way to the first export call.
	private val cached by lazy { Eq.hashKey(snapshot.eqKey) }

	/** Rebuild the payload with fresh containers and the same Rust handles. */
	@Suppress("UNCHECKED_CAST")
	fun clone(): T = Eq.keyClone(raw) as T
	override fun equals(other: Any?): Boolean = other is Key<*> && Eq.sameKey(snapshot.eqKey, other.snapshot.eqKey)
	override fun hashCode(): Int = if (__hasHandle) Eq.hashKey(snapshot.eqKey) else cached
}

/** A path compared by native Rust components. The spelling is retained exactly. */
class PathKey(val path: PathBuf) {
	constructor(path: String) : this(PathBuf(path))
	constructor(path: ByteArray) : this(PathBuf(path))

	// An import runs no code. A singleton set can reach its first export before it hashes a key.
	private val parts by lazy {
		check(Natives.loaded) { "call the export’s path key loader before comparing or hashing paths" }
		Natives.pathComponents(path.bytes)
	}
	private val hash by lazy { parts.contentHashCode() }
	override fun equals(other: Any?): Boolean = other is PathKey && parts.contentEquals(other.parts)
	override fun hashCode(): Int = hash
}

/** An immutable Rust set key retaining the last equal member. Rust owns sorting. */
class BTreeSetKey<T>(items: Iterable<T>) : Iterable<T>, HandleBearing {
	private val table = LinkedHashSet<T>()
	init {
		for (item in items) {
			Eq.member(item)
			table.remove(item)
			table.add(item)
		}
	}
	@RuntimeApi
	override val __hasHandle: Boolean = table.any { Eq.member(it) }
	val size: Int get() = table.size
	operator fun contains(item: T): Boolean = table.contains(item)
	override fun iterator(): Iterator<T> = java.util.Collections.unmodifiableSet(table).iterator()
	fun toList(): List<T> = table.toList()
	override fun equals(other: Any?): Boolean = other is BTreeSetKey<*> && table == other.table
	override fun hashCode(): Int = table.hashCode()
}

/** An immutable Rust map key retaining the last equal key and its value. */
class BTreeMapKey<K, V>(items: Iterable<Pair<K, V>>) : HandleBearing {
	private val table = LinkedHashMap<K, V>()
	init {
		for ((k, v) in items) {
			Eq.member(k)
			Eq.member(v)
			table.remove(k)
			table[k] = v
		}
	}
	@RuntimeApi
	override val __hasHandle: Boolean = table.any { Eq.member(it.key) || Eq.member(it.value) }
	val size: Int get() = table.size
	fun containsKey(key: K): Boolean = table.containsKey(key)
	operator fun get(key: K): V? = table[key]
	val entries: Set<Map.Entry<K, V>> get() = java.util.Collections.unmodifiableMap(table).entries
	fun toList(): List<Pair<K, V>> = table.toList()
	override fun equals(other: Any?): Boolean = other is BTreeMapKey<*, *> && table == other.table
	override fun hashCode(): Int = table.hashCode()
}
