// The borrows every rust2 export's calls return and take. Each keeps the library that made it,
// whose borrow table alone knows it, so its uses go there, and another library's call refuses
// it. Do not edit a copy.

@file:kotlin.OptIn(RuntimeApi::class)

package rust2.std

/** The library of one export, which each borrow it makes keeps. Libraries compare by identity. */
@RuntimeApi
interface __Library {
	/** The bytes or text the borrow of these words holds, copied, throwing once it is invalid. */
	fun __copy(ptr: Long, len: Long, node: Long, epoch: Long): ByteArray
}

/**
 * A checked shared borrow, Rust's `&T`: one a call returned, or one of a value Rust holds for
 * it, as `asRef` makes. Closing it frees such a value, which ends every borrow a call lent
 * from it, and leaves the lender of a returned one alone. Only the export that made it takes
 * it: another's call throws `ClassCastException`.
 */
open class Ref<T> @RuntimeApi constructor(
	private val __library: __Library,
	ptr: Long,
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val __len: Long,
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val __node: Long,
	@RuntimeApi @get:kotlin.jvm.JvmSynthetic val __epoch: Long,
	/** Lenders kept reachable for the lifetime of this borrow. */
	private val __lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(),
	kind: String? = null,
	/** What frees the value Rust holds for this, if any. */
	free: __Drop? = null,
) : AutoCloseable, Arg<T> {
	/** The Rust type borrowed, which the JVM erases from `T`, or null for one its class tells. */
	private val __kind = kind

	/** The handle each use holds. */
	@RuntimeApi
	@get:kotlin.jvm.JvmSynthetic
	val __borrow: __Handle = __Handle(this, ptr, free, "Ref", roots = __roots(__lenders))

	/** What holds the values Rust frees unasked that this borrows from: its own, or its lenders'. */
	internal fun __roots(): kotlin.Array<__Handle>? = if (__borrow.unasked) arrayOf(__borrow) else __borrow.roots

	final override fun close() = __borrow.close(this)

	/**
	 * Its handle, once it is a borrow of [kind] that [library] made, which an unchecked cast, or
	 * a type of this package that every export shares, may have hidden.
	 */
	@RuntimeApi
	@kotlin.jvm.JvmSynthetic
	fun __of(library: __Library, kind: String): __Handle {
		if (__library !== library) throw kotlin.ClassCastException("a borrow another export's library made")
		if (__kind != kind) throw kotlin.ClassCastException("a borrow of ${__kind ?: "an object"}, not of $kind")
		return __borrow
	}

	/** The bytes or text borrowed, copied by the library that lent them. */
	internal fun __bytes(): ByteArray = __borrow.hold {
		val copy = __library.__copy(it, __len, __node, __epoch)
		__Keep.fence(this)
		copy
	}
}

/**
 * The [Ref.__roots] of each of `lenders`, each once, however many share it, so that lending from
 * borrows of one root holds it no more. Null for none, as of objects, whose drop Rust checks.
 */
private fun __roots(lenders: kotlin.Array<kotlin.Any?>): kotlin.Array<__Handle>? {
	var all: kotlin.Array<__Handle>? = null
	for (lender in lenders) {
		val roots = (lender as? Ref<*>)?.__roots() ?: continue
		all = if (all == null) roots else (all.asList() union roots.asList()).toTypedArray()
	}
	return all
}

/** A checked exclusive borrow, Rust's `&mut T`, which also passes as a shared one. */
open class RefMut<T> @RuntimeApi constructor(
	library: __Library,
	ptr: Long,
	len: Long,
	node: Long,
	epoch: Long,
	lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(),
	kind: String? = null,
	free: __Drop? = null,
) : Ref<T>(library, ptr, len, node, epoch, lenders, kind, free)

/** Borrowed UTF-8 text. */
class BorrowedStr @RuntimeApi constructor(library: __Library, ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(), free: __Drop? = null) :
	Ref<Str>(library, ptr, len, node, epoch, lenders, "str", free) {
	override fun equals(other: Any?): Boolean = other is BorrowedStr && copy() == other.copy()
	override fun hashCode(): Int = copy().hashCode()
	/** Copy into an independent string. */
	override fun toString(): String = copy().toString()

	/** Copy into an independent Str. */
	fun copy(): Str = Str.of(__bytes())
}

/** UTF-8 text borrowed exclusively. */
class BorrowedStrMut @RuntimeApi constructor(library: __Library, ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) :
	RefMut<Str>(library, ptr, len, node, epoch, lenders, "str") {
	override fun equals(other: Any?): Boolean = other is BorrowedStrMut && copy() == other.copy()
	override fun hashCode(): Int = copy().hashCode()
	/** Copy into an independent string. */
	override fun toString(): String = copy().toString()

	/** Copy into an independent Str. */
	fun copy(): Str = Str.of(__bytes())
}

/** A borrowed byte slice. */
class BorrowedBytes @RuntimeApi constructor(library: __Library, ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(), free: __Drop? = null) :
	Ref<Bytes>(library, ptr, len, node, epoch, lenders, "[u8]", free) {
	override fun equals(other: Any?): Boolean = other is BorrowedBytes && copy() == other.copy()
	override fun hashCode(): Int = copy().hashCode()
	/** Copy into an independent buffer. */
	fun toByteArray(): ByteArray = __bytes()

	/** Copy into independent bytes. */
	fun copy(): Bytes = Bytes(toByteArray())
}

/** A byte slice borrowed exclusively. */
class BorrowedBytesMut @RuntimeApi constructor(library: __Library, ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) :
	RefMut<Bytes>(library, ptr, len, node, epoch, lenders, "[u8]") {
	override fun equals(other: Any?): Boolean = other is BorrowedBytesMut && copy() == other.copy()
	override fun hashCode(): Int = copy().hashCode()
	/** Copy into an independent buffer. */
	fun toByteArray(): ByteArray = __bytes()

	/** Copy into independent bytes. */
	fun copy(): Bytes = Bytes(toByteArray())
}
