// The handles every rust2 export's objects and borrows own, and what frees them once the GC
// collects their owners, which an app's exports share: one table of holds, and one cleaner.
// Each call into Rust goes through what the library that made the handle gave it, a [__Drop]
// or a [__Checked]. Do not edit a copy.

@file:kotlin.OptIn(RuntimeApi::class)

package rust2.std

/**
 * Frees a Rust value once the GC collects its owner, unless freed first: a phantom
 * reference, which one daemon thread takes off one queue, as every JVM and Android level
 * has. Freeing first is the fast path, and [untrack] makes it the only one.
 */
internal abstract class __Cleanup(owner: Any?) : java.lang.ref.PhantomReference<Any>(owner, QUEUE) {
	// The GC enqueues only a reference still reachable, so each is linked from its stripe's
	// head until freed. The stripe is the making thread's, so threads making objects
	// at once rarely share a lock, and a free from any thread finds it in [stripe].
	private var prev: __Cleanup? = null
	private var next: __Cleanup? = null
	// Final, so a thread the object reaches unsafely still sees it.
	private val stripe = STRIPES[java.lang.Thread.currentThread().hashCode() and (STRIPES.size - 1)]

	protected fun track() {
		val s = stripe
		synchronized(s) {
			next = s.head
			s.head?.prev = this
			s.head = this
		}
	}

	/** Stop tracking, true if this call did: so whatever frees after it frees once. */
	protected fun untrack(): Boolean {
		val s = stripe
		synchronized(s) {
			if (s.head !== this && prev == null) return false
			prev?.next = next
			next?.prev = prev
			if (s.head === this) s.head = next
			prev = null
			next = null
			return true
		}
	}

	/** Run on the cleaner's thread once the owner is collected. */
	protected abstract fun collected()

	private companion object {
		val QUEUE = java.lang.ref.ReferenceQueue<Any>()
		/** One lock and list of the tracked. */
		class Stripe {
			@kotlin.jvm.JvmField var head: __Cleanup? = null
		}

		// A power of two, past the cores a phone or most servers have.
		val STRIPES = Array(64) { Stripe() }

		init {
			val thread = java.lang.Thread({
				while (true) {
					val cleanup = QUEUE.remove() as __Cleanup
					try {
						cleanup.collected()
					} catch (e: Throwable) {
						// What one value's drop threw, uncaught as any thread's is, but ending no
						// other's: every export's values are freed here.
						val thread = java.lang.Thread.currentThread()
						thread.uncaughtExceptionHandler?.uncaughtException(thread, e)
					}
				}
			}, "rust2-std cleaner")
			thread.isDaemon = true
			thread.start()
		}
	}
}

/**
 * A handle [owner] owns, or is lent for a call: each call holds it, so it is freed only
 * once no call does, and a call after [close] throws. [close] of one whose value Rust
 * checks, which [drop] drops, drops the value as Rust's own drop does, throwing while a
 * call borrows it in Rust; of any other, it throws while a call holds it. An owned one is
 * freed once the GC collects [owner], if nothing closed it: it starts in its thread's
 * [__Nursery], and registers with the GC only once it leaves that open.
 */
@RuntimeApi
class __Handle(
	owner: Any,
	@kotlin.jvm.JvmField val raw: Long,
	private val free: __Drop?,
	private val type: String,
	private val drop: __Checked? = null,
	// The values a borrow is lent from that only [free] ends, which Rust aborts on while a use
	// of the borrow holds them, so each hold of this holds them too.
	@kotlin.jvm.JvmField internal val roots: kotlin.Array<__Handle>? = null,
) {
	/** Whether Rust checks nothing as [close] frees it. */
	internal val unasked: Boolean get() = free != null && drop == null

	// The holds, one for the owner until closed and one per call, shifted past a bit set
	// once closed, one set while a [close] that may yet fail decides, and one set once calls
	// contended for them, after which they hold it in [SLOTS]: one word, so a call reads
	// them all at once, and below [HELD] only once no hold is left.
	@kotlin.concurrent.Volatile @kotlin.jvm.JvmField internal var state = HELD

	// What a slot holds for this handle, given once calls first contend for it, before
	// [BIAS]: unique while the handle lives, unlike [raw], which Rust reuses once freed
	// even while a closed handle is still reachable.
	@kotlin.concurrent.Volatile @kotlin.jvm.JvmField internal var key = 0L

	// What frees it once the GC collects its owner, from when it leaves its nursery open.
	// Plain: a free that misses an eviction's write leaves a cleanup that finds it closed.
	private var cleanup: __Collected? = null

	init {
		if (free != null) __Nursery.push(owner, this)
	}

	/**
	 * Register it with the GC as it leaves its nursery, unless closed, when its last hold
	 * frees it. Racing that close, it may register one closed meanwhile, whose cleanup then
	 * finds it closed and frees nothing: [CLOSED], claimed once, decides the one free.
	 */
	internal fun evict(owner: Any) {
		// A close still deciding may leave it open.
		if (state and (CLOSED or CLOSING) == CLOSED) return
		cleanup = __Collected(owner, this)
	}

	/** Hold it for a call, until [release] takes what this returns. Throws once closed. */
	fun hold(): Int {
		if (roots != null) root(roots)
		val n = state
		if (n and (CLOSED or BIAS) == 0L && STATE.compareAndSet(this, n, n + HELD)) return -1
		if (roots == null) return contend()
		try {
			return contend()
		} catch (e: IllegalStateException) {
			for (root in roots) root.release(-1)
			throw e
		}
	}

	// Hold each of [roots] by its count, whose holds need no slot kept.
	private fun root(roots: kotlin.Array<__Handle>) {
		var held = 0
		try {
			for (root in roots) {
				root.count(type)
				held++
			}
		} catch (e: IllegalStateException) {
			while (held > 0) roots[--held].release(-1)
			throw e
		}
	}

	private fun count(borrow: String) {
		while (true) {
			val n = state
			kotlin.check(n and CLOSED == 0L) { "$borrow: a handle or borrow lent from another is invalid, as the other was closed" }
			if (STATE.compareAndSet(this, n, n + HELD)) return
		}
	}

	// [hold] once calls contend for it: in the table, unless another handle or thread has
	// its slot, then in the count, after which later calls go to the table.
	private fun contend(): Int {
		if (state and BIAS != 0L) {
			val i = slot()
			val k = key
			if (SLOTS.compareAndSet(i, 0L, k)) {
				if (state and CLOSED == 0L) return i
				// A close claimed it meanwhile, and may have counted this hold.
				if (!SLOTS.compareAndSet(i, k, 0L)) {
					SLOTS.set(i, 0L)
					release(-1)
				}
				throw IllegalStateException("$type is closed")
			}
		}
		while (true) {
			val n = state
			kotlin.check(n and CLOSED == 0L) { "$type is closed" }
			if (STATE.compareAndSet(this, n, n + HELD)) break
		}
		if (key == 0L) KEY.compareAndSet(this, 0L, KEYS.addAndGet(2))
		while (true) {
			val n = state
			if (n and BIAS != 0L || STATE.compareAndSet(this, n, n or BIAS)) return -1
		}
	}

	// This thread's slot of the table for this handle: a column of a cache line per thread,
	// and a row in it per handle.
	private fun slot(): Int {
		val column = (java.lang.Thread.currentThread().hashCode() * FIBONACCI ushr (32 - COLUMN_BITS))
		return column * STRIDE + row()
	}

	private fun row(): Int = ((raw ushr 4) * FIBONACCI_LONG ushr (64 - ROW_BITS)).toInt()

	fun release(slot: Int) {
		if (slot < 0 || SLOTS.getAndSet(slot, 0L) != key) freed(STATE.addAndGet(this, -HELD))
		if (roots != null) for (root in roots) root.release(-1)
	}

	/**
	 * Close it as [__Handle] says, [owner] reachable until it returns, so a cleanup of the
	 * owner never waits out a drop; again, it does nothing.
	 */
	fun close(owner: Any) {
		if (drop != null) {
			try {
				return closeChecked(drop)
			} finally {
				__Keep.fence(owner)
			}
		}
		while (true) {
			val n = state
			// Another close is deciding: wait for its outcome, which may leave it open.
			if (n and CLOSING != 0L) {
				java.lang.Thread.yield()
				continue
			}
			if (n and CLOSED != 0L) return
			kotlin.check(n and BIAS.inv() == HELD) { "$type: a handle is already borrowed" }
			if (STATE.compareAndSet(this, n, n or CLOSED or CLOSING)) break
		}
		// Claimed closed, so a call holding it in the table after this finds it closed, and
		// one before is in the table. A call that left the table finding it closed held
		// nothing, so the count is still the owner's alone.
		if (listed()) {
			STATE.addAndGet(this, -(CLOSED or CLOSING))
			throw IllegalStateException("$type: a handle is already borrowed")
		}
		state = CLOSED
		freed(CLOSED)
	}

	// [close] of a handle whose value Rust checks.
	private fun closeChecked(drop: __Checked) {
		// Held by no call, as soon after its return: claimed closed so none starts, then the
		// value dropped and the handle freed in one crossing. A call meanwhile throws as
		// closed, as one racing any close may. A drop that passed stored CLOSED itself.
		while (true) {
			while (!STATE.compareAndSet(this, HELD, CLOSED or CLOSING)) {
				if (closeMet(drop)) return
			}
			try {
				drop.close(raw, this)
			} catch (e: Throwable) {
				// Rust refused the drop, before it committed: reopened. It refused before
				// draining what other threads left this one, which may end the borrow that
				// refused it: drained, it tries again.
				if (STATE.compareAndSet(this, CLOSED or CLOSING, HELD)) {
					if (drop.drain(raw)) continue
					throw e
				}
				// Committed, then a `Drop` unwound: Rust freed the handle all the same.
				cleanup?.stop()
				throw e
			}
			cleanup?.stop()
			return
		}
	}

	// [closeChecked] once a call holds it or another close is deciding: whether it is done,
	// rather than to try the one crossing again.
	private fun closeMet(drop: __Checked): Boolean {
		val n = state
		// Another close is deciding: wait for its outcome, which may leave it open. Rust
		// clears CLOSING once the drop can no longer fail, and runs none of the program's
		// code on the deciding thread before then, so a close a `Drop` makes, from any
		// thread, finds it closed rather than waiting on itself. A home runs one queued
		// there only as it drains, which the wait does, for a callback on that home.
		if (n and CLOSING != 0L) {
			drop.drain(0L)
			java.lang.Thread.yield()
			return false
		}
		if (n and CLOSED != 0L) return true
		val slot = try {
			hold()
		} catch (_: IllegalStateException) {
			return false
		}
		try {
			drop.close(raw, null)
		} finally {
			release(slot)
		}
		abandon()
		return true
	}

	// Whether a call holds it in the table.
	private fun listed(): Boolean {
		if (state and BIAS == 0L) return false
		val k = key
		var i = row()
		while (i < SLOTS.length()) {
			if (SLOTS.get(i) == k) return true
			i += STRIDE
		}
		return false
	}

	/**
	 * End a lend, closing the handle, which Rust frees next: a call still holding it would
	 * reach the freed handle, so it throws, as Rust's own check fails once a call borrowed.
	 */
	fun end() {
		abandon()
		kotlin.check(state and BIAS.inv() == CLOSED) { "$type: a call still holds it when its lend ends" }
	}

	/**
	 * Give up the owner's hold, freeing it once no call holds one: once a call moved its
	 * value out, or the GC collected the owner.
	 */
	fun abandon() {
		while (true) {
			val n = state
			// A close is deciding: wait for its outcome, which may leave it open.
			if (n and CLOSING != 0L) {
				java.lang.Thread.yield()
				continue
			}
			if (n and CLOSED != 0L) return
			if (STATE.compareAndSet(this, n, n or CLOSED)) break
		}
		// Claimed closed, so each call holding it in the table did so before: count them.
		if (state and BIAS != 0L) {
			val k = key
			var i = row()
			while (i < SLOTS.length()) {
				if (SLOTS.get(i) == k) {
					STATE.addAndGet(this, HELD)
					if (!SLOTS.compareAndSet(i, k, k or REVOKED)) STATE.addAndGet(this, -HELD)
				}
				i += STRIDE
			}
		}
		release(-1)
	}

	// Free it once no hold is left, which happens once.
	private fun freed(n: Long) {
		if (n < HELD && free != null) {
			cleanup?.stop()
			free.drop(raw)
		}
	}

	/** Run [block] with the raw handle, held until it returns. */
	inline fun <R> hold(block: (Long) -> R): R {
		val slot = hold()
		try {
			return block(raw)
		} finally {
			release(slot)
		}
	}

	private companion object {
		const val CLOSED = 1L
		const val BIAS = 2L
		const val CLOSING = 4L
		const val HELD = 8L
		// Set in a slot whose hold a close counted.
		const val REVOKED = 1L
		// Once calls contend for a handle's count, each holds it in a slot of SLOTS instead,
		// so threads sharing a handle write nothing in common. A close that would free the
		// handle claims it closed first, then counts each hold it finds there, which lets go
		// through the count, so the last to let go frees it: ffi/tests/hold.rs models this.
		// A cache line of rows to a column, which the thread picks, and a row per handle: two
		// threads in one column, or two handles in one row on one thread, use the count.
		const val ROW_BITS = 3
		const val COLUMN_BITS = 8
		// Two cache lines to a column, of which it uses one's worth, so a column shares no line
		// with the next wherever the array starts.
		const val STRIDE = 2 shl ROW_BITS
		const val FIBONACCI = -0x61c88647
		const val FIBONACCI_LONG = -0x61c8864680b583ebL
		val SLOTS = java.util.concurrent.atomic.AtomicLongArray(STRIDE shl COLUMN_BITS)
		val STATE: java.util.concurrent.atomic.AtomicLongFieldUpdater<__Handle> =
			java.util.concurrent.atomic.AtomicLongFieldUpdater.newUpdater(__Handle::class.java, "state")
		val KEY: java.util.concurrent.atomic.AtomicLongFieldUpdater<__Handle> =
			java.util.concurrent.atomic.AtomicLongFieldUpdater.newUpdater(__Handle::class.java, "key")
		// The last key given, in steps of two, so a key's low bit is clear for [REVOKED].
		val KEYS = java.util.concurrent.atomic.AtomicLong()
	}
}

/** What frees an owned handle once the GC collects [owner]: a call still holding it frees it once it returns. */
private class __Collected(owner: Any, private val handle: __Handle) : __Cleanup(owner) {
	init {
		track()
	}

	override fun collected() {
		untrack()
		handle.abandon()
	}

	/** Stop it, as the handle is freed first. */
	fun stop() {
		untrack()
	}
}

/**
 * The latest owned handles a thread was returned, each beside its owner, which a free
 * leaves without the GC's registration, a phantom reference linked under a lock, which
 * costs more than the rest of a return and its close together. One that leaves it open,
 * pushed out by later returns or with its nursery once the GC drops that, registers then.
 */
private class __Nursery {
	// Kept reachable while here, so an eviction can register them. Only the thread
	// whose [__Ring] reaches it touches these, until [flush], once nothing reaches that.
	@kotlin.jvm.JvmField val owners = arrayOfNulls<Any>(LEN)
	@kotlin.jvm.JvmField val handles = arrayOfNulls<__Handle>(LEN)

	/**
	 * Register each handle still open, once the GC collected the ring that reached this,
	 * and let go of them all, so none waits on the others to be collected. The collector
	 * stopped the thread that filled them after its last push, which orders its writes
	 * before this.
	 */
	fun flush() {
		for (i in 0 until LEN) {
			handles[i]?.evict(owners[i]!!)
			handles[i] = null
			owners[i] = null
		}
	}

	companion object {
		/**
		 * How many of the latest objects returned a nursery holds: an object dropped
		 * unclosed is freed only once this many more were returned on its thread, or the
		 * GC dropped its nursery, so it bounds what a dropped object keeps of Rust's.
		 */
		const val LEN = 64

		// Each thread's ring, held weakly, which a collection that reaches it while the
		// thread is not pushing drops: so an idle thread's nursery keeps what it holds only
		// until such a collection and one more, not forever.
		private val RINGS = java.lang.ThreadLocal<java.lang.ref.WeakReference<__Ring>>()

		/** Put [handle], which [owner] owns, in this thread's nursery, oldest out. */
		fun push(owner: Any, handle: __Handle) {
			var ring = RINGS.get()?.get()
			if (ring == null) {
				ring = __Ring(__Nursery())
				__Flush(ring)
				RINGS.set(java.lang.ref.WeakReference(ring))
			}
			ring.push(owner, handle)
		}
	}
}

/** What a thread holds of its nursery, only weakly, so the GC drops an idle one. */
private class __Ring(@kotlin.jvm.JvmField val nursery: __Nursery) {
	// The oldest slot once full.
	private var next = 0

	fun push(owner: Any, handle: __Handle) {
		val n = nursery
		val i = next
		n.handles[i]?.evict(n.owners[i]!!)
		n.owners[i] = owner
		n.handles[i] = handle
		next = (i + 1) and (__Nursery.LEN - 1)
		// Its flush must not run while this pushes, and no plain store keeps it reachable.
		__Keep.fence(this)
	}
}

/** Keeps an object reachable up to here, by the strongest means the platform has. */
@RuntimeApi
object __Keep {
	// Decided once, so the compiler folds the branch away.
	@kotlin.jvm.JvmField val REFERENCE = try {
		java.lang.ref.Reference::class.java.getMethod("reachabilityFence", Any::class.java)
		true
	} catch (e: NoSuchMethodException) {
		false
	}

	/**
	 * `Reference.reachabilityFence` where the platform has it, free on HotSpot, which
	 * Android adds at API 28. Elsewhere a monitor held on [o], which keeps [o] a root while
	 * held, and which no earlier write is ordered after.
	 */
	fun fence(o: Any?) {
		if (o == null) return
		if (REFERENCE) java.lang.ref.Reference.reachabilityFence(o) else synchronized(o) {}
	}
}

/** What flushes a ring's nursery once the GC collects the ring. */
private class __Flush(ring: __Ring) : __Cleanup(ring) {
	private val nursery = ring.nursery

	init {
		track()
	}

	override fun collected() {
		untrack()
		nursery.flush()
	}
}

/** Frees a raw handle, through the library that made it: a `fun interface`, so the handle crosses unboxed. */
@RuntimeApi
fun interface __Drop {
	fun drop(raw: Long)
}

/** Drops the value of a raw handle, which Rust checks, through the library that made it. */
@RuntimeApi
interface __Checked {
	/**
	 * Drop the value, then, given its [closing] handle, free the handle too if the drop
	 * passed, storing that handle's state closed once the drop can no longer fail.
	 */
	fun close(raw: Long, closing: __Handle?)

	/**
	 * Run the drops other threads left this one, true if any ran, which may end the borrow
	 * that refused a close of [raw], or 0 for no handle.
	 */
	fun drain(raw: Long): Boolean
}
