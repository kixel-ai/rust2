/** A checked shared borrow. Closing a returned borrow leaves its lender alone. */
abstract class Ref<T> internal constructor(
	ptr: Long,
	internal val __len: Long,
	internal val __node: Long,
	internal val __epoch: Long,
	/** Lenders kept reachable for the lifetime of this borrow. */
	private val __lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>(),
) : AutoCloseable {
	internal val __borrow = _Native.__Handle(this, ptr, null, "Ref")
	final override fun close() = __borrow.close(this)

	internal val __handle: _Native.__Handle get() = __borrow
}

/** A checked exclusive borrow, also usable for shared access. */
abstract class RefMut<T> internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) :
	Ref<T>(ptr, len, node, epoch, lenders)

/** Borrowed UTF-8 text. */
class BorrowedStr internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) :
	Ref<Str>(ptr, len, node, epoch, lenders) {
	override fun equals(other: Any?): Boolean = other is BorrowedStr && copy() == other.copy()
	override fun hashCode(): Int = copy().hashCode()
	/** Copy into an independent string. */
	override fun toString(): String = copy().toString()

	/** Copy into an independent Str. */
	fun copy(): Str = Str.of(__bytes_of(this))
}

/** UTF-8 text borrowed exclusively. */
class BorrowedStrMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) :
	RefMut<Str>(ptr, len, node, epoch, lenders) {
	override fun equals(other: Any?): Boolean = other is BorrowedStrMut && copy() == other.copy()
	override fun hashCode(): Int = copy().hashCode()
	/** Copy into an independent string. */
	override fun toString(): String = copy().toString()

	/** Copy into an independent Str. */
	fun copy(): Str = Str.of(__bytes_of(this))
}

/** A borrowed byte slice. */
class BorrowedBytes internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) :
	Ref<Bytes>(ptr, len, node, epoch, lenders) {
	override fun equals(other: Any?): Boolean = other is BorrowedBytes && copy() == other.copy()
	override fun hashCode(): Int = copy().hashCode()
	/** Copy into an independent buffer. */
	fun toByteArray(): ByteArray = __bytes_of(this)

	/** Copy into independent bytes. */
	fun copy(): Bytes = Bytes(toByteArray())
}

/** A byte slice borrowed exclusively. */
class BorrowedBytesMut internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) :
	RefMut<Bytes>(ptr, len, node, epoch, lenders) {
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
