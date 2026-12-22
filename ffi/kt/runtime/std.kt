// rust2-std's Kotlin package: what every rust2 export's Kotlin binding shares, whatever its
// package, so two exports in one app agree on `Bytes`, `Waker`, `Mut`, and the types of
// types.kt. Each export's library registers the native methods `Bytes` reads Rust's memory
// through as it loads, all alike, since each reads and frees through the buffer's owner. Do
// not edit a copy.

@file:kotlin.jvm.JvmName("Std")
@file:kotlin.OptIn(RuntimeApi::class, kotlin.ExperimentalUnsignedTypes::class)

package rust2.std

/**
 * The number of rust2-std's ABI this package is of, which each export's binding checks as it
 * loads, against the one its library was built with. A field, not a constant, so the check
 * reads the package on the class path rather than the one the binding compiled against.
 */
@kotlin.jvm.JvmField
val ABI: Int = 2

/**
 * Marks what only rust2's generated bindings use: how a [Bytes] or a value of types.kt
 * crosses JNI, which changes with rust2-std's ABI. Plain Java cannot reach any of it.
 */
@kotlin.RequiresOptIn("only rust2's generated bindings use this, which changes with rust2-std's ABI", kotlin.RequiresOptIn.Level.ERROR)
@kotlin.annotation.Retention(kotlin.annotation.AnnotationRetention.BINARY)
@kotlin.annotation.Target(
	kotlin.annotation.AnnotationTarget.CLASS,
	kotlin.annotation.AnnotationTarget.FUNCTION,
	kotlin.annotation.AnnotationTarget.PROPERTY,
)
annotation class RuntimeApi

/** Wakes a future's poller. Rust may call [wake] from any thread, any number of times. */
fun interface Waker {
	fun wake()
}

/** A value a call takes `&mut`, which Rust writes back into [value] once it returns, errors included. */
class Mut<T>(var value: T)

/**
 * What a call only reads: a value itself, or a checked borrow of one. [Str], [Bytes], a
 * record, and a borrow each pass as they are, and a list or an array through [of]. Only this
 * package and the generated bindings implement it: a call throws `ClassCastException` for any
 * other, or for another export's borrow, rather than copying it.
 */
interface Arg<out T> {
	companion object {
		/** [value], a list or an array, for a call to read. */
		@kotlin.jvm.JvmStatic
		fun <T> of(value: T): Arg<T> = Viewed(value)

		/** [value]'s numbers, which Java passes by their bits. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("ofUnsigned")
		fun of(value: UShortArray): Arg<UShortArray> = Viewed(value)

		/** [value]'s numbers, which Java passes by their bits. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("ofUnsigned")
		fun of(value: UIntArray): Arg<UIntArray> = Viewed(value)

		/** [value]'s numbers, which Java passes by their bits. */
		@kotlin.jvm.JvmStatic
		@kotlin.jvm.JvmName("ofUnsigned")
		fun of(value: ULongArray): Arg<ULongArray> = Viewed(value)
	}
}

/** An [Arg] of a value whose class implements none. */
private class Viewed<T>(val value: T) : Arg<T>

/** The value [arg] passes, which is no borrow. */
@RuntimeApi
@kotlin.jvm.JvmSynthetic
@kotlin.Suppress("UNCHECKED_CAST")
fun <T> viewed(arg: Arg<T>): T = if (arg is Viewed) arg.value else arg as T

/**
 * Bytes Rust returned, or a record holds, read only through these methods: no view of
 * Rust's memory escapes, so nothing reads it once freed. Up to 1 KiB from Rust are copied
 * into Kotlin's memory. Longer ones stay in Rust's buffer, each read a crossing, and are
 * freed once the GC finds no `Bytes` reaching it, its slices included. Any export takes the
 * bytes another returned, as each reads them through the library that made them.
 */
class Bytes private constructor(
	// Kotlin's bytes, or null for a direct buffer's or Rust's.
	private val array: ByteArray?,
	// A direct buffer's bytes, or null for Kotlin's array or Rust's.
	private val direct: java.nio.ByteBuffer?,
	// Rust's buffer, which every slice of it holds.
	private val lent: Lent?,
	// Where these start in [array], [direct], or [lent].
	private val offset: Int,
	/** How many bytes these hold. */
	val size: Int,
) : Arg<Bytes> {
	/** [bytes] held without a copy, as a record passed in takes them. */
	constructor(bytes: ByteArray) : this(bytes, null, null, 0, bytes.size)

	/**
	 * The bytes of [buffer] from its position until its limit, held without a copy, so a
	 * later write to them shows here; its position and limit may change freely. A direct
	 * buffer's cross to Rust in one copy straight from its memory, as a `MediaCodec`
	 * output's do; a heap buffer's array is shared, or copied if read-only. Write none of a
	 * direct buffer's bytes while a call reads them, a race whose copy is undefined.
	 */
	constructor(buffer: java.nio.ByteBuffer) : this(
		if (buffer.isDirect) null else heap(buffer),
		// A duplicate, whose position and limit the caller's changes leave alone.
		if (buffer.isDirect) buffer.duplicate() else null,
		null,
		if (buffer.isDirect) buffer.position() else if (buffer.hasArray()) buffer.arrayOffset() + buffer.position() else 0,
		buffer.remaining(),
	)

	/** The byte at [index], throwing `IndexOutOfBoundsException` out of range. */
	operator fun get(index: Int): Byte {
		if (index < 0 || index >= size) throw kotlin.IndexOutOfBoundsException("index $index of $size bytes")
		array?.let { return it[offset + index] }
		direct?.let { return it.get(offset + index) }
		return lent!!.let { Natives.get(it, it.owner, offset + index) }
	}

	/** The bytes from [startIndex] until [endIndex], sharing these without a copy. */
	fun slice(startIndex: Int, endIndex: Int = size): Bytes {
		range(startIndex, endIndex)
		return Bytes(array, direct, lent, offset + startIndex, endIndex - startIndex)
	}

	/**
	 * Copy the bytes from [startIndex] until [endIndex] into [destination] at
	 * [destinationOffset], returning it, as `ByteArray.copyInto` does.
	 */
	fun copyInto(destination: ByteArray, destinationOffset: Int = 0, startIndex: Int = 0, endIndex: Int = size): ByteArray {
		range(startIndex, endIndex)
		val n = endIndex - startIndex
		if (destinationOffset < 0 || destinationOffset > destination.size - n) {
			throw kotlin.IndexOutOfBoundsException("$n bytes at $destinationOffset of ${destination.size}")
		}
		val array = array
		if (array != null) return array.copyInto(destination, destinationOffset, offset + startIndex, offset + endIndex)
		val direct = direct
		if (direct != null) {
			view(direct, startIndex, endIndex).get(destination, destinationOffset, n)
			return destination
		}
		if (n > 0) lent!!.let { Natives.copy(it, it.owner, offset + startIndex, n, destination, destinationOffset) }
		return destination
	}

	/**
	 * Copy the bytes from [startIndex] until [endIndex] into [destination] at its position,
	 * which moves past them, returning it, as `ByteBuffer.put` does: one copy, straight
	 * into a direct buffer's memory, such as a `MediaCodec` input's. Throws
	 * `BufferOverflowException` past its limit and `ReadOnlyBufferException` for a
	 * read-only one, writing nothing. Touch none of a direct one's bytes meanwhile.
	 */
	fun copyInto(destination: java.nio.ByteBuffer, startIndex: Int = 0, endIndex: Int = size): java.nio.ByteBuffer {
		range(startIndex, endIndex)
		val n = endIndex - startIndex
		if (destination.isReadOnly) throw java.nio.ReadOnlyBufferException()
		if (destination.remaining() < n) throw java.nio.BufferOverflowException()
		val array = array
		if (array != null) return destination.put(array, offset + startIndex, n)
		val direct = direct
		if (direct != null) return destination.put(view(direct, startIndex, endIndex))
		val at = destination.position()
		if (n > 0) lent!!.let {
			when (destination.isDirect) {
				// Read once first, as [held] reads a direct buffer passed in.
				true -> Natives.copyDirect(it, it.owner, offset + startIndex, n, destination.also { d -> d.get(at) }, at)
				false -> Natives.copy(it, it.owner, offset + startIndex, n, destination.array(), destination.arrayOffset() + at)
			}
		}
		val moved: java.nio.Buffer = destination
		moved.position(at + n)
		return destination
	}

	/**
	 * What holds the bytes, kept alive across a call passing them: Kotlin's array, a direct
	 * buffer, or Rust's buffer. A direct buffer's is read once here first, so one Android has
	 * made inaccessible, as `MediaCodec` does on releasing it, throws `IllegalStateException`
	 * before Rust reads its memory, which JNI does unchecked.
	 */
	@RuntimeApi
	@get:kotlin.jvm.JvmSynthetic
	val held: Any? get() = array ?: direct?.also { if (size > 0) it.get(offset) } ?: lent

	/** Rust's owner of the bytes, which a call passing them shares without a copy; [DIRECT] for a direct buffer's, which it copies from its memory, or 0 for Kotlin's array. */
	@RuntimeApi
	@get:kotlin.jvm.JvmSynthetic
	val owner: Long get() = lent?.owner ?: if (direct != null) DIRECT else 0L

	/** Where the bytes start in what holds them. */
	@RuntimeApi
	@get:kotlin.jvm.JvmSynthetic
	val start: Int get() = offset

	/** The bytes, copied. */
	fun toByteArray(): ByteArray = array?.copyOfRange(offset, offset + size) ?: copyInto(ByteArray(size))

	/** Whether [other] holds the same bytes, wherever each keeps them. */
	override fun equals(other: Any?): Boolean =
		this === other || other is Bytes && size == other.size && contents() == other.contents()

	/** A hash of the bytes, as [equals] compares them. */
	override fun hashCode(): Int = contents().hashCode()

	// The bytes as a buffer: Kotlin's or a direct buffer's in place, Rust's copied across in one call.
	private fun contents(): java.nio.ByteBuffer = when {
		array != null -> java.nio.ByteBuffer.wrap(array, offset, size)
		direct != null -> view(direct, 0, size)
		else -> java.nio.ByteBuffer.wrap(toByteArray())
	}

	// The bytes from [startIndex] until [endIndex] of [direct], apart from its own position
	// and limit. Set through `Buffer`, whose `position` and `limit` every JVM and Android has.
	private fun view(direct: java.nio.ByteBuffer, startIndex: Int, endIndex: Int): java.nio.ByteBuffer {
		val view = direct.duplicate()
		val moved: java.nio.Buffer = view
		moved.limit(offset + endIndex).position(offset + startIndex)
		return view
	}

	private fun range(startIndex: Int, endIndex: Int) {
		if (startIndex < 0 || startIndex > endIndex || endIndex > size) {
			throw kotlin.IndexOutOfBoundsException("$startIndex until $endIndex of $size bytes")
		}
	}

	companion object {
		/** The owner a direct buffer's bytes cross a call with, which no buffer Rust lends has. */
		@RuntimeApi
		const val DIRECT: Long = -1L

		/**
		 * The [size] bytes Rust lent through [owner], read through the library that made them,
		 * and freed once the GC collects every `Bytes` reaching them through [lender], the
		 * library that lent them, which counts what it has lent.
		 */
		@RuntimeApi
		@kotlin.jvm.JvmSynthetic
		fun lent(owner: Long, lender: Long, size: Int): Bytes = Bytes(null, null, Lent(owner, lender), 0, size)

		/** The class whose native methods each export's library registers as it loads. */
		@RuntimeApi
		@kotlin.jvm.JvmSynthetic
		fun natives(): java.lang.Class<*> = Natives::class.java

		/** Publish native path support after JNI registration succeeds. */
		@RuntimeApi
		@kotlin.jvm.JvmSynthetic
		fun registered() { Natives.loaded = true }

		/** [buffer]'s array, shared, or for a read-only one a copy of its bytes from its position. */
		private fun heap(buffer: java.nio.ByteBuffer): ByteArray = when (buffer.hasArray()) {
			true -> buffer.array()
			false -> ByteArray(buffer.remaining()).also { buffer.duplicate().get(it) }
		}
	}
}

/**
 * Rust's buffer, which [owner] holds, freed through [lender] once the GC collects this. Each
 * read passes it to the native method reading the buffer, as JNI keeps an argument reachable
 * until the call returns, on every JVM and Android level.
 */
internal class Lent(@kotlin.jvm.JvmField val owner: Long, lender: Long) {
	init {
		Free(this, owner, lender)
	}
}

/**
 * The native methods [Bytes] reads and frees Rust's buffers through, which every export's
 * library registers alike as it loads: each reads through the buffer's owner, and frees
 * through the function [lender] points at, the lending library's, which counts its lends.
 */
internal object Natives {
	@Volatile var loaded = false
	@kotlin.jvm.JvmStatic external fun pathComponents(path: ByteArray): ByteArray

	@kotlin.jvm.JvmStatic external fun get(lent: Lent, owner: Long, index: Int): Byte

	@kotlin.jvm.JvmStatic external fun copy(lent: Lent, owner: Long, start: Int, len: Int, destination: ByteArray, at: Int)

	@kotlin.jvm.JvmStatic external fun copyDirect(lent: Lent, owner: Long, start: Int, len: Int, destination: java.nio.ByteBuffer, at: Int)

	@kotlin.jvm.JvmStatic external fun free(owner: Long, lender: Long)
}

/**
 * Frees a lent buffer once the GC collects its [Lent]: a phantom reference, which one daemon
 * thread takes off one queue, as every JVM and Android level has.
 */
private class Free(lent: Lent, private val owner: Long, private val lender: Long) : java.lang.ref.PhantomReference<Any>(lent, QUEUE) {
	// The GC enqueues only a reference still reachable, so each is linked from its stripe's
	// head until freed. The stripe is the making thread's, so threads lending at once rarely
	// share a lock.
	private var prev: Free? = null
	private var next: Free? = null
	private val stripe = STRIPES[java.lang.Thread.currentThread().hashCode() and (STRIPES.size - 1)]

	init {
		val s = stripe
		synchronized(s) {
			next = s.head
			s.head?.prev = this
			s.head = this
		}
	}

	fun collected() {
		val s = stripe
		synchronized(s) {
			prev?.next = next
			next?.prev = prev
			if (s.head === this) s.head = next
		}
		Natives.free(owner, lender)
	}

	private class Stripe {
		@kotlin.jvm.JvmField var head: Free? = null
	}

	private companion object {
		val QUEUE = java.lang.ref.ReferenceQueue<Any>()

		// A power of two, past the cores a phone or most servers have.
		val STRIPES = Array(64) { Stripe() }

		init {
			val thread = java.lang.Thread({
				while (true) (QUEUE.remove() as Free).collected()
			}, "rust2-std cleaner")
			thread.isDaemon = true
			thread.start()
		}
	}
}
