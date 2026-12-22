/**
 * A checked shared borrow, Rust's `&T`: one a call returned, or one of a value Rust holds for
 * it, as `asRef` makes. Closing it frees such a value, which ends every borrow a call lent
 * from it, and leaves the lender of a returned one alone.
 */
open class Ref<T> internal constructor(
	ptr: Long,
	internal val __len: Long,
	internal val __node: Long,
	internal val __epoch: Long,
	/** Lenders kept reachable for the lifetime of this borrow. */
	private val __lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(),
	kind: String = "",
	/** What frees the value Rust holds for this, if any. */
	free: _Native.__Drop? = null,
) : AutoCloseable, Arg<T> {
	internal val __borrow = _Native.__Handle(this, ptr, free, "Ref", roots = __roots(__lenders))

	/** What holds the values Rust frees unasked that this borrows from: its own, or its lenders'. */
	internal fun __roots(): kotlin.Array<_Native.__Handle>? = if (__borrow.unasked) arrayOf(__borrow) else __borrow.roots

	/** The Rust type borrowed, which the JVM erases from `T`. */
	private val __kind = kind

	final override fun close() = __borrow.close(this)

	internal val __handle: _Native.__Handle get() = __borrow

	/** Its handle, once it is a borrow of [kind], which an unchecked cast may have hidden. */
	internal fun __of(kind: String): _Native.__Handle {
		if (__kind != kind) throw kotlin.ClassCastException("a borrow of ${__kind}, not of $kind")
		return __borrow
	}
}

/**
 * The [Ref.__roots] of each of `lenders`, each once, however many share it, so that lending from
 * borrows of one root holds it no more. Null for none, as of objects, whose drop Rust checks.
 */
private fun __roots(lenders: kotlin.Array<kotlin.Any?>): kotlin.Array<_Native.__Handle>? {
	var all: kotlin.Array<_Native.__Handle>? = null
	for (lender in lenders) {
		val roots = (lender as? Ref<*>)?.__roots() ?: continue
		all = if (all == null) roots else (all.asList() union roots.asList()).toTypedArray()
	}
	return all
}

/** A checked exclusive borrow, Rust's `&mut T`, which also passes as a shared one. */
open class RefMut<T> internal constructor(
	ptr: Long,
	len: Long,
	node: Long,
	epoch: Long,
	lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(),
	kind: String = "",
	free: _Native.__Drop? = null,
) : Ref<T>(ptr, len, node, epoch, lenders, kind, free)

/**
 * A checked `&str` of a copy of this text, which Rust holds until the borrow closes, for calls
 * to lend from or to share.
 */
fun Str.asRef(): BorrowedStr {
	val loan = LongArray(5)
	_Native.__str_as_ref(bytes, loan)
	val len = loan[1]
	val lender = loan[4]
	return BorrowedStr(loan[0], len, loan[2], loan[3], free = _Native.__Drop { _Native.__buf_free(it, len, lender) })
}

/**
 * A checked `&[u8]` of a copy of these bytes, which Rust holds until the borrow closes, for
 * calls to lend from or to share.
 */
fun Bytes.asRef(): BorrowedBytes {
	val loan = LongArray(5)
	_Native.__buf_as_ref(held, owner, start, size, loan)
	val len = loan[1]
	val lender = loan[4]
	return BorrowedBytes(loan[0], len, loan[2], loan[3], free = _Native.__Drop { _Native.__buf_free(it, len, lender) })
}

/** Borrowed UTF-8 text. */
class BorrowedStr internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(), free: _Native.__Drop? = null) :
	Ref<Str>(ptr, len, node, epoch, lenders, "str", free) {
	override fun equals(other: Any?): Boolean = other is BorrowedStr && copy() == other.copy()
	override fun hashCode(): Int = copy().hashCode()
	/** Copy into an independent string. */
	override fun toString(): String = copy().toString()

	/** Copy into an independent Str. */
	fun copy(): Str = Str.of(__bytes_of(this))
}

/** UTF-8 text borrowed exclusively. */
class BorrowedStrMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) :
	RefMut<Str>(ptr, len, node, epoch, lenders, "str") {
	override fun equals(other: Any?): Boolean = other is BorrowedStrMut && copy() == other.copy()
	override fun hashCode(): Int = copy().hashCode()
	/** Copy into an independent string. */
	override fun toString(): String = copy().toString()

	/** Copy into an independent Str. */
	fun copy(): Str = Str.of(__bytes_of(this))
}

/** A borrowed byte slice. */
class BorrowedBytes internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(), free: _Native.__Drop? = null) :
	Ref<Bytes>(ptr, len, node, epoch, lenders, "[u8]", free) {
	override fun equals(other: Any?): Boolean = other is BorrowedBytes && copy() == other.copy()
	override fun hashCode(): Int = copy().hashCode()
	/** Copy into an independent buffer. */
	fun toByteArray(): ByteArray = __bytes_of(this)

	/** Copy into independent bytes. */
	fun copy(): Bytes = Bytes(toByteArray())
}

/** A byte slice borrowed exclusively. */
class BorrowedBytesMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) :
	RefMut<Bytes>(ptr, len, node, epoch, lenders, "[u8]") {
	override fun equals(other: Any?): Boolean = other is BorrowedBytesMut && copy() == other.copy()
	override fun hashCode(): Int = copy().hashCode()
	/** Copy into an independent buffer. */
	fun toByteArray(): ByteArray = __bytes_of(this)

	/** Copy into independent bytes. */
	fun copy(): Bytes = Bytes(toByteArray())
}

/** What `ref`, a borrow of bytes or text, holds, copied. */
internal fun __bytes_of(ref: Ref<*>): ByteArray = ref.__borrow.hold {
	val copy = _Native.__copy_ref(it, ref.__len, ref.__node, ref.__epoch)
	_Native.__Keep.fence(ref)
	copy
}
