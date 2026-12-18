/** A checked shared borrow. Closing a returned borrow leaves its lender alone. */
abstract class Ref<T> internal constructor(
	ptr: Long,
	internal val __len: Long,
	internal val __node: Long,
	internal val __epoch: Long,
) : AutoCloseable {
	internal val __borrow = _Native.__Handle(this, ptr, null, "Ref")
	final override fun close() = __borrow.close(this)

	internal val __handle: _Native.__Handle get() = __borrow
}

/** A checked exclusive borrow, also usable for shared access. */
abstract class RefMut<T> internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) :
	Ref<T>(ptr, len, node, epoch)

/** Borrowed UTF-8 text. */
class BorrowedStr internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) :
	Ref<Str>(ptr, len, node, epoch) {
	/** Copy into an independent string. */
	override fun toString(): String = copy().toString()

	/** Copy into an independent Str. */
	fun copy(): Str = __borrow.hold { Str.of(_Native.__copy_ref(it, __len, __node, __epoch)) }
}

/** A borrowed byte slice. */
class BorrowedBytes internal constructor(ptr: Long, len: Long, node: Long, epoch: Long) :
	Ref<Bytes>(ptr, len, node, epoch) {
	/** Copy into an independent buffer. */
	fun toByteArray(): ByteArray = __borrow.hold { _Native.__copy_ref(it, __len, __node, __epoch) }

	/** Copy into independent bytes. */
	fun copy(): Bytes = Bytes(toByteArray())
}

